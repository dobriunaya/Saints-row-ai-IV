import math
import random

import pygame

import settings as S


class Enemy:
    def __init__(self, x, y, w, h, hp):
        self.rect = pygame.Rect(x, y, w, h)
        self.hp = hp
        self.max_hp = hp
        self.dead = False
        self.flash = 0
        self.hit_cd = 0

    def take_damage(self, amount, particles):
        if self.dead:
            return
        self.hp -= amount
        self.flash = 8
        particles.burst(self.rect.centerx, self.rect.centery, 8, (255, 220, 120), 4, 20)
        if self.hp <= 0:
            self.dead = True
            particles.burst(self.rect.centerx, self.rect.centery, 22, S.COLOR_ZIN, 7, 32)

    def flash_color(self, base):
        if self.flash > 0:
            return (255, 255, 255)
        return base


class Trooper(Enemy):
    def __init__(self, x, y, level=0):
        super().__init__(x, y - 52, 30, 52, S.TROOPER_HP + level * 8)
        self.dir = random.choice([-1, 1])
        self.home_platform = None
        self.shoot_cd = random.randint(0, S.TROOPER_SHOOT_CD)
        self.anim = random.uniform(0, 6)
        self.kind = "trooper"
        self.damage = S.TROOPER_DAMAGE + level

    def update(self, player, world, projectiles):
        if self.flash > 0:
            self.flash -= 1
        self.anim += 0.15
        self.vy = getattr(self, "vy", 0) + S.GRAVITY
        self.rect.y += int(self.vy)
        self.on_ground = False
        for plat in world.platforms:
            if self.rect.colliderect(plat) and self.vy > 0:
                self.rect.bottom = plat.top
                self.vy = 0
                self.on_ground = True
                if self.home_platform is None:
                    self.home_platform = plat
        if self.home_platform:
            plat = self.home_platform
            self.rect.x += int(self.dir * S.TROOPER_SPEED)
            if self.rect.right > plat.right - 4:
                self.rect.right = plat.right - 4
                self.dir = -1
            if self.rect.left < plat.left + 4:
                self.rect.left = plat.left + 4
                self.dir = 1
        dist = math.hypot(player.rect.centerx - self.rect.centerx, player.rect.centery - self.rect.centery)
        self.shoot_cd -= 1
        if dist < 560 and self.shoot_cd <= 0 and not player.dead:
            self.shoot_cd = S.TROOPER_SHOOT_CD + random.randint(-20, 30)
            sx, sy = self.rect.centerx, self.rect.centery - 6
            dx, dy = player.rect.centerx - sx, player.rect.centery - sy
            d = math.hypot(dx, dy) or 1
            sp = 7.5
            projectiles.append(
                EnemyShot(sx, sy, dx / d * sp, dy / d * sp, self.damage)
            )
        if self.rect.y > S.GROUND_Y + 200:
            self.dead = True

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        color = self.flash_color(S.COLOR_ZIN)
        head = pygame.Rect(body.centerx - 8, body.y, 16, 14)
        pygame.draw.rect(surface, color, head, border_radius=5)
        pygame.draw.rect(surface, (20, 40, 30), (head.x + 3, head.y + 4, 10, 5), border_radius=2)
        torso = pygame.Rect(body.centerx - 10, body.y + 14, 20, 20)
        pygame.draw.rect(surface, self.flash_color(S.COLOR_ZIN_DARK), torso, border_radius=3)
        leg_phase = math.sin(self.anim) * 4
        for i in range(2):
            lx = body.centerx - 7 + i * 9
            pygame.draw.rect(surface, color, (lx, body.y + 34, 7, 14 + (leg_phase if i == 0 else -leg_phase)))
        gun_x = body.centerx + self.dir * 14
        pygame.draw.rect(surface, (60, 60, 70), (gun_x - 3, body.y + 18, 12, 5))
        bar = pygame.Rect(body.x - 4, body.y - 12, 30, 4)
        pygame.draw.rect(surface, S.COLOR_HP_BACK, bar)
        pygame.draw.rect(surface, S.COLOR_HP, (bar.x, bar.y, bar.w * self.hp / self.max_hp, 4))


class EnemyShot:
    def __init__(self, x, y, vx, vy, damage):
        self.x = x
        self.y = y
        self.vx = vx
        self.vy = vy
        self.damage = damage
        self.radius = 6
        self.life = 140
        self.dead = False
        self.friendly = False

    def rect(self):
        return pygame.Rect(self.x - self.radius, self.y - self.radius, self.radius * 2, self.radius * 2)

    def update(self):
        self.x += self.vx
        self.y += self.vy
        self.life -= 1
        if self.life <= 0 or self.y > S.GROUND_Y:
            self.dead = True

    def draw(self, surface, camera):
        px, py = camera.apply_point(self.x, self.y)
        pygame.draw.circle(surface, S.COLOR_ENEMY_SHOT, (int(px), int(py)), self.radius)
        pygame.draw.circle(surface, (255, 220, 220), (int(px), int(py)), 2)


class Drone(Enemy):
    def __init__(self, x, y, level=0):
        super().__init__(x, y, 36, 24, S.DRONE_HP + level * 4)
        self.base_y = y
        self.t = random.uniform(0, 6)
        self.diving = False
        self.dive_vx = 0
        self.dive_vy = 0
        self.kind = "drone"
        self.damage = S.DRONE_DAMAGE + level

    def update(self, player, world, projectiles):
        if self.flash > 0:
            self.flash -= 1
        self.t += 0.06
        pcx, pcy = player.rect.center
        cx, cy = self.rect.center
        dist = math.hypot(pcx - cx, pcy - cy)
        if not self.diving:
            target_x = pcx + (60 if cx < pcx else -60)
            self.rect.x += int(max(-S.DRONE_SPEED, min(S.DRONE_SPEED, (target_x - cx) * 0.04)))
            self.rect.y = int(self.base_y + math.sin(self.t) * 14)
            if dist < 240 and abs(pcy - cy) < 200:
                self.diving = True
                d = dist or 1
                self.dive_vx = (pcx - cx) / d * S.DRONE_SPEED * 2.2
                self.dive_vy = (pcy - cy) / d * S.DRONE_SPEED * 2.2
        else:
            self.rect.x += int(self.dive_vx)
            self.rect.y += int(self.dive_vy)
            self.dive_vy += 0.15
            if self.rect.y > S.GROUND_Y - 10 or self.rect.y < 0:
                self.dead = True
        if self.rect.y > S.GROUND_Y + 100:
            self.dead = True

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        color = self.flash_color(S.COLOR_DRONE)
        pygame.draw.ellipse(surface, color, body)
        pygame.draw.ellipse(surface, (60, 120, 140), body, 2)
        eye_c = (body.centerx, body.centery)
        pygame.draw.circle(surface, (255, 60, 60), eye_c, 5)
        rotor_y = body.y - 3
        rotor_w = 14 + int(math.sin(self.t * 6) * 6)
        pygame.draw.line(surface, (180, 220, 240), (body.centerx - rotor_w, rotor_y), (body.centerx + rotor_w, rotor_y), 2)
        bar = pygame.Rect(body.x, body.y - 10, 36, 3)
        pygame.draw.rect(surface, S.COLOR_HP_BACK, bar)
        pygame.draw.rect(surface, S.COLOR_HP, (bar.x, bar.y, bar.w * self.hp / self.max_hp, 3))


class Warden(Enemy):
    def __init__(self, x, y):
        super().__init__(x, y - 96, 56, 96, S.WARDEN_HP)
        self.state = "chase"
        self.state_t = 0
        self.anim = 0
        self.kind = "warden"
        self.shoot_cd = 60
        self.dir = 1

    def update(self, player, world, projectiles):
        if self.flash > 0:
            self.flash -= 1
        self.anim += 0.1
        self.vy = getattr(self, "vy", 0) + S.GRAVITY
        self.rect.y += int(self.vy)
        for plat in world.platforms:
            if self.rect.colliderect(plat) and self.vy > 0:
                self.rect.bottom = plat.top
                self.vy = 0
        self.state_t -= 1
        pcx = player.rect.centerx
        self.dir = 1 if pcx > self.rect.centerx else -1
        if self.state == "chase":
            self.rect.x += int(self.dir * S.WARDEN_SPEED)
            self.shoot_cd -= 1
            if self.shoot_cd <= 0:
                self.shoot_cd = 70
                sx, sy = self.rect.centerx, self.rect.centery - 10
                base = math.atan2(player.rect.centery - sy, pcx - sx)
                for off in (-0.25, 0, 0.25):
                    sp = 8.5
                    projectiles.append(
                        EnemyShot(sx, sy, math.cos(base + off) * sp, math.sin(base + off) * sp, S.WARDEN_DAMAGE)
                    )
            if self.state_t <= 0 and abs(pcx - self.rect.centerx) < 620:
                self.state = "windup"
                self.state_t = 45
        elif self.state == "windup":
            if self.state_t <= 0:
                self.state = "dash"
                self.state_t = 40
                self.dash_vx = self.dir * S.WARDEN_DASH_SPEED
        elif self.state == "dash":
            self.rect.x += int(self.dash_vx)
            if self.state_t <= 0:
                self.state = "chase"
                self.state_t = 90
        if self.rect.left < 0:
            self.rect.left = 0
        if self.rect.right > S.WORLD_W:
            self.rect.right = S.WORLD_W
        if self.rect.y > S.GROUND_Y + 200:
            self.rect.bottom = S.GROUND_Y
            self.vy = 0

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        color = self.flash_color(S.COLOR_WARDEN)
        dark = self.flash_color(S.COLOR_WARDEN_DARK)
        if self.state == "windup":
            pygame.draw.ellipse(surface, (255, 120, 60), body.inflate(24, 24), 3)
        head = pygame.Rect(body.centerx - 12, body.y, 24, 22)
        pygame.draw.rect(surface, color, head, border_radius=8)
        pygame.draw.rect(surface, (255, 240, 120), (head.x + 4, head.y + 8, 16, 5), border_radius=2)
        torso = pygame.Rect(body.centerx - 18, body.y + 22, 36, 40)
        pygame.draw.rect(surface, dark, torso, border_radius=6)
        pygame.draw.rect(surface, color, torso, 3, border_radius=6)
        leg_phase = math.sin(self.anim) * 6
        for i in range(2):
            lx = body.centerx - 14 + i * 18
            pygame.draw.rect(surface, color, (lx, body.y + 62, 12, 30 + (leg_phase if i == 0 else -leg_phase)))
        pygame.draw.rect(surface, (60, 60, 75), (body.centerx + self.dir * 20 - 5, body.y + 26, 34, 8))
        bar_w = 300
        bar = pygame.Rect((S.SCREEN_W - bar_w) // 2, 84, bar_w, 14)
        pygame.draw.rect(surface, S.COLOR_HP_BACK, bar)
        pygame.draw.rect(surface, (230, 50, 70), (bar.x, bar.y, bar.w * self.hp / self.max_hp, 14))
        pygame.draw.rect(surface, (255, 200, 200), bar, 2)


def spawn_wave(world, player, kills, level):
    enemies = []
    rnd = random.Random()
    for b in world.buildings:
        if rnd.random() < 0.35:
            x = b.rect.x + 40 + rnd.randint(0, max(0, b.rect.w - 80))
            if abs(x - player.rect.x) > 500:
                enemies.append(Trooper(x, b.rect.y, level))
    for i in range(4 + kills // 8):
        x = rnd.randint(max(0, int(player.rect.x) - 900), min(S.WORLD_W - 100, int(player.rect.x) + 900))
        enemies.append(Drone(x, rnd.randint(150, 420), level))
    return enemies


class Zinyak(Enemy):
    def __init__(self, x):
        super().__init__(x, S.GROUND_Y - 460, 90, 120, S.ZINYAK_HP)
        self.state = "hover"
        self.state_t = 240
        self.anim = 0.0
        self.kind = "zinyak"
        self.shoot_cd = 70
        self.dir = 1
        self.spawned_drones = False
        self.invulnerable = False
        self.damage = S.ZINYAK_DAMAGE

    def update(self, player, world, projectiles):
        if self.flash > 0:
            self.flash -= 1
        self.anim += 0.06
        self.state_t -= 1
        pcx = player.rect.centerx
        self.dir = 1 if pcx > self.rect.centerx else -1
        if self.state == "hover":
            self.invulnerable = False
            self.rect.x += int(self.dir * 2.0)
            self.rect.y = int(S.GROUND_Y - 460 + math.sin(self.anim) * 40)
            self.shoot_cd -= 1
            if self.shoot_cd <= 0:
                self.shoot_cd = 60
                cx, cy = self.rect.center
                for i in range(14):
                    a = i / 14 * math.tau + self.anim
                    projectiles.append(EnemyShot(cx, cy, math.cos(a) * 6, math.sin(a) * 6, 14))
            if self.state_t <= 0:
                self.state = "shield"
                self.state_t = 180
                self.invulnerable = True
                self.spawned_drones = False
        else:
            self.invulnerable = True
            self.rect.x += int(self.dir * 3.0)
            self.rect.y = int(S.GROUND_Y - 400 + math.sin(self.anim * 2) * 25)
            self.shoot_cd -= 1
            if self.shoot_cd <= 0:
                self.shoot_cd = 30
                sx, sy = self.rect.centerx, self.rect.bottom
                dx = pcx - sx
                base = math.atan2(player.rect.centery - sy, dx)
                for off in (-0.35, 0, 0.35):
                    sp = 9.0
                    projectiles.append(
                        EnemyShot(sx, sy, math.cos(base + off) * sp, math.sin(base + off) * sp, 14)
                    )
            if self.state_t <= 0:
                self.state = "hover"
                self.state_t = 240
        self.rect.x = max(0, min(S.WORLD_W - self.rect.w, self.rect.x))

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        color = self.flash_color(S.COLOR_ZINYAK)
        dark = self.flash_color(S.COLOR_ZINYAK_DARK)
        if self.invulnerable:
            pygame.draw.circle(surface, (120, 200, 255), body.center, int(self.rect.w * 0.95), 4)
            glow = body.inflate(20, 20)
            pygame.draw.ellipse(surface, (60, 120, 200), glow, 2)
        head = pygame.Rect(body.centerx - 20, body.y, 40, 30)
        pygame.draw.rect(surface, dark, head, border_radius=8)
        pygame.draw.rect(surface, (255, 220, 100), (head.x + 6, head.y + 10, 28, 8), border_radius=3)
        torso = pygame.Rect(body.centerx - 34, body.y + 30, 68, 60)
        pygame.draw.rect(surface, color, torso, border_radius=8)
        pygame.draw.rect(surface, dark, torso, 4, border_radius=8)
        core = pygame.Rect(body.centerx - 12, body.y + 50, 24, 24)
        pulse = 2 + int(abs(math.sin(self.anim * 2)) * 3)
        pygame.draw.circle(surface, (255, 160, 60), core.center, 12 + pulse)
        for i in range(2):
            ax = body.centerx - 46 + i * 80
            pygame.draw.rect(surface, dark, (ax, body.y + 34, 24, 56), border_radius=6)
        cannon_x = body.centerx + self.dir * 30 - 10
        pygame.draw.rect(surface, (70, 70, 90), (cannon_x, body.y + 90, 20, 34))
        for i in range(2):
            lx = body.centerx - 28 + i * 36
            pygame.draw.rect(surface, dark, (lx, body.y + 90, 22, 30), border_radius=4)
        bar_w = 420
        bar = pygame.Rect((S.SCREEN_W - bar_w) // 2, 104, bar_w, 16)
        pygame.draw.rect(surface, S.COLOR_HP_BACK, bar)
        pygame.draw.rect(surface, (190, 90, 255), (bar.x, bar.y, bar.w * max(0, self.hp / self.max_hp), 16))
        pygame.draw.rect(surface, (255, 220, 120), bar, 2)
