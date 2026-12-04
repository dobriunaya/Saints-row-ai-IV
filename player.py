import math

import pygame

import settings as S


class Player:
    def __init__(self, x, y):
        self.rect = pygame.Rect(x, y, S.PLAYER_W, S.PLAYER_H)
        self.vx = 0.0
        self.vy = 0.0
        self.on_ground = False
        self.facing = 1
        self.hp = S.PLAYER_HP
        self.max_hp = S.PLAYER_HP
        self.jumps_left = S.MAX_JUMPS
        self.sprinting = False
        self.slamming = False
        self.slam_landed = False
        self.jump_held = False
        self.invuln = 0
        self.blast_cd = 0
        self.held_prop = None
        self.anim = 0.0
        self.dead = False

    def take_damage(self, amount, particles):
        if self.invuln > 0 or self.dead:
            return False
        self.hp -= amount
        self.invuln = S.INVULN_FRAMES
        particles.burst(self.rect.centerx, self.rect.centery, 12, (255, 80, 80), 4, 24)
        if self.hp <= 0:
            self.hp = 0
            self.dead = True
        return True

    def heal(self, amount):
        self.hp = min(self.max_hp, self.hp + amount)

    def move_and_collide(self, platforms):
        self.rect.x += int(self.vx)
        for plat in platforms:
            if self.rect.colliderect(plat):
                if self.vx > 0:
                    self.rect.right = plat.left
                elif self.vx < 0:
                    self.rect.left = plat.right
                self.vx = 0
        self.rect.y += int(self.vy)
        self.on_ground = False
        for plat in platforms:
            if self.rect.colliderect(plat):
                if self.vy > 0:
                    self.rect.bottom = plat.top
                    if self.slamming:
                        self.slamming = False
                        self.slam_landed = True
                    self.on_ground = True
                    self.vy = 0
                elif self.vy < 0:
                    self.rect.top = plat.bottom
                    self.vy = 0
        if self.rect.left < 0:
            self.rect.left = 0
            self.vx = 0
        if self.rect.right > S.WORLD_W:
            self.rect.right = S.WORLD_W
            self.vx = 0
        if self.rect.y > S.GROUND_Y + 300:
            self.rect.y = S.GROUND_Y - self.rect.height
            self.vy = 0

    def update(self, keys, mouse_pos, world, particles):
        if self.invuln > 0:
            self.invuln -= 1
        if self.blast_cd > 0:
            self.blast_cd -= 1
        self.slam_landed = False

        self.sprinting = (keys[pygame.K_LSHIFT] or keys[pygame.K_RSHIFT]) and self.on_ground
        speed = S.PLAYER_SPEED * (S.SPRINT_MULT if self.sprinting else 1.0)

        self.vx = 0
        if keys[pygame.K_a] or keys[pygame.K_LEFT]:
            self.vx = -speed
            self.facing = -1
        if keys[pygame.K_d] or keys[pygame.K_RIGHT]:
            self.vx = speed
            self.facing = 1

        if (keys[pygame.K_w] or keys[pygame.K_UP] or keys[pygame.K_SPACE]) and self.jumps_left > 0 and not self.jump_held:
            self.vy = S.JUMP_VEL * (0.85 if self.jumps_left < S.MAX_JUMPS else 1.0)
            self.jumps_left -= 1
            self.on_ground = False
            if self.jumps_left < S.MAX_JUMPS:
                particles.ring(self.rect.centerx, self.rect.bottom, S.COLOR_ACCENT, 14, 5)
        self.jump_held = keys[pygame.K_w] or keys[pygame.K_UP] or keys[pygame.K_SPACE]

        if (keys[pygame.K_s] or keys[pygame.K_DOWN]) and not self.on_ground and not self.slamming:
            self.slamming = True
            self.vy = S.SLAM_VEL

        if self.slamming:
            self.vy = S.SLAM_VEL
            self.vx = 0

        self.vy = min(self.vy + S.GRAVITY, S.MAX_FALL)
        if self.on_ground:
            self.jumps_left = S.MAX_JUMPS

        self.move_and_collide(world.platforms)

        if self.sprinting and (self.vx != 0):
            particles.trail(self.rect.centerx - self.facing * 12, self.rect.centery + 10, S.COLOR_ACCENT)

        if self.held_prop:
            p = self.held_prop
            mx, my = mouse_pos
            wx = mx + self.cam_offset_x
            wy = my + self.cam_offset_y
            dx = wx - p.rect.centerx
            dy = wy - p.rect.centery
            p.rect.x += int(max(-14, min(14, dx * 0.3)))
            p.rect.y += int(max(-14, min(14, dy * 0.3)))
            p.home_y = p.rect.y
            p.vx = 0
            p.vy = 0

        self.anim += 0.25 if self.on_ground and self.vx != 0 else 0.05

    def slam_impact(self, enemies, particles, projectiles):
        if not self.slam_landed:
            return 0
        cx, cy = self.rect.centerx, self.rect.bottom
        particles.ring(cx, cy, (255, 200, 80), 34, 10)
        particles.burst(cx, cy, 20, (255, 160, 60), 7, 30)
        kills = 0
        for e in enemies:
            d = math.hypot(e.rect.centerx - cx, e.rect.centery - cy)
            if d < S.SLAM_RADIUS:
                e.take_damage(S.SLAM_DAMAGE, particles)
                if e.dead:
                    kills += 1
        for pr in projectiles:
            if math.hypot(pr.x - cx, pr.y - cy) < S.SLAM_RADIUS:
                pr.dead = True
        return kills

    def try_grab(self, props):
        if self.held_prop:
            p = self.held_prop
            p.held = False
            p.thrown = False
            p.home_y = p.rect.y
            self.held_prop = None
            return "drop"
        best = None
        best_d = S.TK_RANGE
        pcx, pcy = self.rect.center
        for p in props:
            if p.held or p.hp <= 0:
                continue
            d = math.hypot(p.rect.centerx - pcx, p.rect.centery - pcy)
            if d < best_d:
                best_d = d
                best = p
        if best:
            best.held = True
            best.thrown = False
            self.held_prop = best
            return "grab"
        return None

    def throw_prop(self):
        p = self.held_prop
        if not p:
            return False
        p.held = False
        p.thrown = True
        p.vx = self.facing * S.THROW_SPEED
        p.vy = -4
        self.held_prop = None
        return True

    def fire_blast(self, mouse_pos, camera):
        if self.blast_cd > 0 or self.held_prop:
            return None
        self.blast_cd = S.BLAST_COOLDOWN
        sx, sy = self.rect.centerx + self.facing * 20, self.rect.centery - 6
        wx = mouse_pos[0] + camera.x
        wy = mouse_pos[1] + camera.y
        dx, dy = wx - sx, wy - sy
        dist = math.hypot(dx, dy) or 1
        vx = dx / dist * S.BLAST_SPEED
        vy = dy / dist * S.BLAST_SPEED
        from objects import Projectile

        return Projectile(sx, sy, vx, vy, S.BLAST_DAMAGE, True, S.COLOR_BLAST, 8)

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        if self.invuln > 0 and (self.invuln // 4) % 2 == 0:
            return
        jump_x = 4 if self.on_ground else 0
        legs_phase = math.sin(self.anim) * 6 if self.on_ground else 0
        hair_rect = pygame.Rect(body.x + 8, body.y - 6, 18, 12)
        head = pygame.Rect(body.centerx - 9 + jump_x, body.y + 2, 18, 18)
        if self.sprinting:
            aura = body.inflate(26, 26)
            pygame.draw.ellipse(surface, (120, 60, 180), aura)
        pygame.draw.rect(surface, S.COLOR_SKIN, head, border_radius=6)
        pygame.draw.rect(surface, (20, 15, 25), hair_rect, border_radius=4)
        torso = pygame.Rect(body.centerx - 11 + jump_x, body.y + 20, 22, 22)
        pygame.draw.rect(surface, S.COLOR_SAINTS, torso, border_radius=5)
        pygame.draw.rect(surface, S.COLOR_SAINTS_DARK, torso, 2, border_radius=5)
        for i in range(2):
            lx = body.centerx - 8 + i * 12 + jump_x
            ly = body.y + 42
            swing = legs_phase if self.on_ground else (4 if self.vy < 0 else -2)
            pygame.draw.rect(surface, (50, 40, 70), (lx, ly, 8, 14 + (swing if i == 0 else -swing)))
            pygame.draw.rect(surface, (200, 200, 210), (lx - 1, ly + 12, 10, 4))
        arm_x = body.centerx + self.facing * 14 + jump_x
        arm_y = body.y + 24
        pygame.draw.rect(surface, S.COLOR_SKIN, (arm_x - 3, arm_y, 8, 16), border_radius=3)
        if self.held_prop:
            pygame.draw.circle(surface, S.COLOR_ACCENT, (arm_x, arm_y - 4), 10, 2)
        eye_x = head.centerx + self.facing * 5
        pygame.draw.circle(surface, (30, 20, 40), (eye_x, head.centery - 2), 2)
