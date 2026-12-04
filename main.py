import random
import sys

import pygame

import settings as S
from enemies import Drone, Warden, Zinyak, spawn_wave
from hud import Hud
from objects import ParticleSystem, spawn_clusters, spawn_props
from player import Player
from world import Camera, City, Snow

MENU = "menu"
PLAYING = "playing"
PAUSED = "paused"
GAME_OVER = "game_over"
VICTORY = "victory"


class Game:
    def __init__(self):
        pygame.init()
        self.screen = pygame.display.set_mode((S.SCREEN_W, S.SCREEN_H))
        pygame.display.set_caption(S.TITLE)
        self.clock = pygame.time.Clock()
        self.hud = Hud()
        self.state = MENU
        self.running = True
        self.theme = "winter"
        self.announce = ""
        self.announce_t = 0
        self.prev_cam_x = 0
        self.time_frames = 0
        self.reset_world()

    def reset_world(self):
        self.time_frames = 0
        self.city = City(theme=self.theme)
        self.snow = Snow() if self.theme == "winter" else None
        self.camera = Camera(self.city.world_w)
        start_x = 150
        self.player = Player(start_x, S.GROUND_Y - S.PLAYER_H - 4)
        self.player.cam_offset_x = 0
        self.player.cam_offset_y = 0
        self.props = spawn_props(self.city)
        self.clusters = 0
        self.level = 1
        self.kills = 0
        self.enemies = spawn_wave(self.city, self.player, 0, 0)
        self.projectiles = []
        self.particles = ParticleSystem()
        self.warden = None
        self.warden_pending = False
        self.next_warden = S.WARDEN_KILLS
        self.wardens_defeated = 0
        self.zinyak = None
        self.clusters_list = spawn_clusters(self.city)
        self.set_announce("ЗАЧИСТИ СИМУЛЯЦИЮ!")

    def set_announce(self, text, t=120):
        self.announce = text
        self.announce_t = t

    def handle_events(self):
        for event in pygame.event.get():
            if event.type == pygame.QUIT:
                self.running = False
            elif event.type == pygame.KEYDOWN:
                if self.state == MENU:
                    if event.key == pygame.K_ESCAPE:
                        self.running = False
                    elif event.key in (pygame.K_1, pygame.K_KP1):
                        self.theme = "winter"
                        self.reset_world()
                    elif event.key in (pygame.K_2, pygame.K_KP2):
                        self.theme = "classic"
                        self.reset_world()
                    elif event.key == pygame.K_RETURN:
                        self.reset_world()
                        self.state = PLAYING
                elif self.state == PLAYING:
                    if event.key == pygame.K_ESCAPE:
                        self.state = PAUSED
                    elif event.key == pygame.K_e:
                        result = self.player.try_grab(self.props)
                        if result == "grab":
                            self.set_announce("ТЕЛЕКИНЕЗ!", 40)
                    elif event.key == pygame.K_r:
                        self.reset_world()
                elif self.state == PAUSED:
                    if event.key == pygame.K_ESCAPE:
                        self.state = PLAYING
                    elif event.key == pygame.K_r:
                        self.reset_world()
                        self.state = PLAYING
                elif self.state == GAME_OVER:
                    if event.key == pygame.K_RETURN:
                        self.reset_world()
                        self.state = PLAYING
                    elif event.key == pygame.K_ESCAPE:
                        self.state = MENU
                elif self.state == VICTORY:
                    if event.key == pygame.K_RETURN:
                        self.reset_world()
                        self.state = PLAYING
                    elif event.key == pygame.K_ESCAPE:
                        self.state = MENU
            elif event.type == pygame.MOUSEBUTTONDOWN and self.state == PLAYING:
                if event.button == 1:
                    if self.player.held_prop:
                        self.player.throw_prop()
                    else:
                        pr = self.player.fire_blast(event.pos, self.camera)
                        if pr:
                            self.projectiles.append(pr)
                elif event.button == 3 and self.player.held_prop:
                    self.player.try_grab(self.props)

    def update_player_world_collisions(self):
        p = self.player
        if p.held_prop and p.held_prop.hp <= 0:
            p.held_prop = None
        self.camera.update(p.rect)
        p.cam_offset_x = self.camera.x
        p.cam_offset_y = self.camera.y

        if p.sprinting and abs(p.vx) > 0:
            for e in self.enemies:
                if not e.dead and p.rect.inflate(8, 8).colliderect(e.rect):
                    e.take_damage(2, self.particles)
                    if e.dead:
                        self.on_enemy_death(e)

        if p.slam_landed:
            pass

        for pr in self.projectiles:
            if pr.friendly:
                for e in self.enemies:
                    if not e.dead and pr.rect().colliderect(e.rect):
                        e.take_damage(pr.damage, self.particles)
                        pr.dead = True
                        if e.dead:
                            self.on_enemy_death(e)
                        break
                if self.warden and not self.warden.dead and pr.rect().colliderect(self.warden.rect):
                    self.warden.take_damage(pr.damage, self.particles)
                    pr.dead = True
                z = self.zinyak
                if z and not z.dead and pr.rect().colliderect(z.rect):
                    if not z.invulnerable:
                        z.take_damage(pr.damage, self.particles)
                    pr.dead = True
            else:
                if pr.rect().colliderect(p.rect):
                    if p.take_damage(pr.damage, self.particles) and p.dead:
                        self.state = GAME_OVER
                    pr.dead = True

        for e in self.enemies:
            if not e.dead and e.hit_cd <= 0 and e.rect.colliderect(p.rect):
                e.hit_cd = 40
                if e.kind == "drone":
                    e.dead = True
                    self.particles.burst(e.rect.centerx, e.rect.centery, 18, S.COLOR_DRONE, 6, 28)
                if p.take_damage(e.damage, self.particles) and p.dead:
                    self.state = GAME_OVER
            if e.hit_cd > 0:
                e.hit_cd -= 1

        w = self.warden
        if w and not w.dead and w.hit_cd <= 0 and w.rect.colliderect(p.rect):
            w.hit_cd = 40
            if p.take_damage(S.WARDEN_DAMAGE, self.particles) and p.dead:
                self.state = GAME_OVER
        if w and w.hit_cd > 0:
            w.hit_cd -= 1

        z = self.zinyak
        if z and not z.dead and z.hit_cd <= 0 and z.rect.colliderect(p.rect):
            z.hit_cd = 40
            if p.take_damage(S.ZINYAK_DAMAGE, self.particles) and p.dead:
                self.state = GAME_OVER
        if z and z.hit_cd > 0:
            z.hit_cd -= 1

        for prop in self.props:
            if prop.thrown and abs(prop.vx) + abs(prop.vy) > 6:
                for e in self.enemies:
                    if not e.dead and prop.rect.colliderect(e.rect):
                        e.take_damage(60, self.particles)
                        prop.hp = 0
                        prop.thrown = False
                        if e.dead:
                            self.on_enemy_death(e)
                if self.warden and not self.warden.dead and prop.rect.colliderect(self.warden.rect):
                    self.warden.take_damage(45, self.particles)
                    prop.hp = 0
                    prop.thrown = False
                z = self.zinyak
                if z and not z.dead and prop.rect.colliderect(z.rect):
                    if not z.invulnerable:
                        z.take_damage(45, self.particles)
                    prop.hp = 0
                    prop.thrown = False

        for c in self.clusters_list:
            if not c.dead and c.rect.colliderect(p.rect):
                c.dead = True
                self.clusters += S.CLUSTER_VALUE
                if self.clusters % S.CLUSTERS_PER_LEVEL == 0:
                    self.level += 1
                    p.heal(S.LEVEL_HEAL)
                    self.set_announce(f"УРОВЕНЬ {self.level}!", 90)

        slam_kills = p.slam_impact(self.enemies, self.particles, self.projectiles)
        if slam_kills:
            self.kills += slam_kills
        z = self.zinyak
        if z and not z.dead and p.slam_landed and z.rect.colliderect(p.rect.inflate(120, 160)):
            if not z.invulnerable:
                z.take_damage(60, self.particles)

        self.enemies = [e for e in self.enemies if not e.dead]
        self.props = [pr for pr in self.props if pr.hp > 0]
        self.projectiles = [pr for pr in self.projectiles if not pr.dead]
        self.clusters_list = [c for c in self.clusters_list if not c.dead]

        if self.warden and self.warden.dead:
            self.warden = None
            self.kills += 1
            self.wardens_defeated += 1
            if self.wardens_defeated >= S.WARDENS_BEFORE_FINALE:
                self.player.heal(60)
                self.set_announce("ЗИНЬЯК — ФИНАЛЬНЫЙ БОСС!", 180)
                zx = max(50, min(S.WORLD_W - 120, self.player.rect.x + 600))
                self.zinyak = Zinyak(zx)
            else:
                self.player.heal(40)
                self.set_announce("ВОРДЕН ПОВЕРЖЕН!", 120)
                for i in range(12):
                    x = self.player.rect.x + random.randint(-300, 300)
                    y = S.GROUND_Y - random.randint(40, 240)
                    from objects import Cluster

                    self.clusters_list.append(Cluster(x, y))

        z = self.zinyak
        if z and not z.dead and z.state == "shield" and not z.spawned_drones:
            z.spawned_drones = True
            for i in range(2):
                self.enemies.append(Drone(max(0, z.rect.x - 150 + i * 300), z.rect.y + 60))

        if z and z.dead and self.state == PLAYING:
            self.kills += 1
            self.state = VICTORY

        if not self.zinyak and not self.warden and not self.warden_pending and self.wardens_defeated < S.WARDENS_BEFORE_FINALE and self.kills >= self.next_warden:
            self.warden_pending = True
            self.set_announce("ВОРДЕН ПРИБЫВАЕТ!", 90)
            wx = self.player.rect.x + random.choice([-700, 700])
            wx = max(50, min(S.WORLD_W - 120, wx))
            self.warden = Warden(wx, S.GROUND_Y)
            self.warden_pending = False
            self.next_warden += S.WARDEN_KILLS

    def on_enemy_death(self, e):
        self.kills += 1
        from objects import Cluster

        for i in range(random.randint(2, 4)):
            self.clusters_list.append(
                Cluster(e.rect.centerx + random.randint(-40, 40), e.rect.centery - random.randint(0, 60))
            )

    def update(self):
        if self.state != PLAYING:
            if self.theme == "winter" and self.snow:
                self.snow.update()
            return
        cam_dx = self.camera.x - self.prev_cam_x
        self.prev_cam_x = self.camera.x
        if self.snow:
            self.snow.update(cam_dx)
        self.time_frames += 1
        mouse_pos = pygame.mouse.get_pos()
        keys = pygame.key.get_pressed()
        self.player.update(keys, mouse_pos, self.city, self.particles)
        self.update_player_world_collisions()
        for e in self.enemies:
            e.update(self.player, self.city, self.projectiles)
        if self.warden:
            self.warden.update(self.player, self.city, self.projectiles)
        if self.zinyak:
            self.zinyak.update(self.player, self.city, self.projectiles)
        for pr in self.projectiles:
            pr.update()
        for prop in self.props:
            prop.update(self.city.platforms)
        for c in self.clusters_list:
            c.update()
        self.particles.update()
        if self.announce_t > 0:
            self.announce_t -= 1

    def draw_world(self):
        self.city.draw_background(self.screen, self.camera)
        for c in self.clusters_list:
            c.draw(self.screen, self.camera)
        for prop in self.props:
            prop.draw(self.screen, self.camera)
        for e in self.enemies:
            e.draw(self.screen, self.camera)
        if self.warden:
            self.warden.draw(self.screen, self.camera)
        if self.zinyak:
            self.zinyak.draw(self.screen, self.camera)
        self.city.draw(self.screen, self.camera)
        self.player.draw(self.screen, self.camera)
        for pr in self.projectiles:
            pr.draw(self.screen, self.camera)
        self.particles.draw(self.screen, self.camera)

    def draw(self):
        if self.state == MENU:
            self.city.draw_background(self.screen, self.camera)
            self.city.draw(self.screen, self.camera)
            if self.snow:
                self.snow.draw(self.screen)
            self.hud.draw_menu(self.screen, self.theme)
        else:
            self.draw_world()
            if self.snow:
                self.snow.draw(self.screen)
            self.hud.draw_game(
                self.screen,
                self.player,
                self.clusters,
                self.level,
                self.kills,
                self.warden,
                self.announce,
                self.announce_t,
                self.time_frames,
            )
            if self.state == PAUSED:
                self.hud.draw_pause(self.screen)
            elif self.state == GAME_OVER:
                self.hud.draw_game_over(self.screen, self.clusters, self.kills, self.time_frames)
            elif self.state == VICTORY:
                self.hud.draw_victory(self.screen, self.clusters, self.kills, self.time_frames)
        pygame.display.flip()

    def run(self):
        try:
            while self.running:
                self.handle_events()
                self.update()
                self.draw()
                self.clock.tick(S.FPS)
        except KeyboardInterrupt:
            pass
        except pygame.error as e:
            print("Ошибка отображения, симуляция остановлена:", e)
        finally:
            pygame.quit()
        print(f"Симуляция завершена. Кластеры: {self.clusters}, убито: {self.kills}. Спасибо, Босс!")
        sys.exit(0)


if __name__ == "__main__":
    Game().run()
