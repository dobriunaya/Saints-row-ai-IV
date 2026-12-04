import math
import random

import pygame

import settings as S


class Particle:
    def __init__(self, x, y, vx, vy, color, life, size=4, gravity=0.15):
        self.x = x
        self.y = y
        self.vx = vx
        self.vy = vy
        self.color = color
        self.life = life
        self.max_life = life
        self.size = size
        self.gravity = gravity

    def update(self):
        self.x += self.vx
        self.y += self.vy
        self.vy += self.gravity
        self.life -= 1

    def draw(self, surface, camera):
        if self.life <= 0:
            return
        px, py = camera.apply_point(self.x, self.y)
        k = self.life / self.max_life
        r = max(1, int(self.size * k))
        pygame.draw.circle(surface, self.color, (int(px), int(py)), r)


class ParticleSystem:
    def __init__(self):
        self.particles = []

    def burst(self, x, y, count, color, speed=5, life=30, size=4, gravity=0.15):
        for _ in range(count):
            a = random.uniform(0, math.tau)
            v = random.uniform(speed * 0.3, speed)
            self.particles.append(
                Particle(x, y, math.cos(a) * v, math.sin(a) * v - 1, color, int(life * random.uniform(0.6, 1.2)), size, gravity)
            )

    def trail(self, x, y, color):
        self.particles.append(Particle(x, y, random.uniform(-0.5, 0.5), random.uniform(-0.5, 0.5), color, 18, 5, 0.0))

    def ring(self, x, y, color, count=26, speed=8):
        for i in range(count):
            a = i / count * math.tau
            self.particles.append(Particle(x, y, math.cos(a) * speed, math.sin(a) * speed * 0.6, color, 24, 5, 0.05))

    def update(self):
        for p in self.particles:
            p.update()
        self.particles = [p for p in self.particles if p.life > 0]

    def draw(self, surface, camera):
        for p in self.particles:
            p.draw(surface, camera)


class Projectile:
    def __init__(self, x, y, vx, vy, damage, friendly, color, radius=6):
        self.x = x
        self.y = y
        self.vx = vx
        self.vy = vy
        self.damage = damage
        self.friendly = friendly
        self.color = color
        self.radius = radius
        self.life = 120
        self.dead = False

    def rect(self):
        return pygame.Rect(self.x - self.radius, self.y - self.radius, self.radius * 2, self.radius * 2)

    def update(self):
        self.x += self.vx
        self.y += self.vy
        self.life -= 1
        if self.life <= 0 or self.y > S.GROUND_Y + 50:
            self.dead = True

    def draw(self, surface, camera):
        px, py = camera.apply_point(self.x, self.y)
        pygame.draw.circle(surface, self.color, (int(px), int(py)), self.radius)
        pygame.draw.circle(surface, (255, 255, 255), (int(px), int(py)), max(1, self.radius - 3))


class Cluster:
    def __init__(self, x, y):
        self.x = x
        self.y = y
        self.base_y = y
        self.t = random.uniform(0, math.tau)
        self.dead = False
        self.rect = pygame.Rect(x - 9, y - 9, 18, 18)

    def update(self):
        self.t += 0.08
        self.y = self.base_y + math.sin(self.t) * 6
        self.rect.y = self.y - 9

    def draw(self, surface, camera):
        px, py = camera.apply_point(self.x, self.y)
        glow = pygame.Rect(px - 12, py - 12, 24, 24)
        pygame.draw.rect(surface, (60, 160, 190), glow, border_radius=6)
        pygame.draw.rect(surface, S.COLOR_CLUSTER, (px - 7, py - 7, 14, 14), border_radius=4)
        pygame.draw.rect(surface, (255, 255, 255), (px - 3, py - 3, 6, 6))


class Prop:
    def __init__(self, x, y, w, h, color, kind):
        self.rect = pygame.Rect(x, y, w, h)
        self.home_y = y
        self.vx = 0.0
        self.vy = 0.0
        self.color = color
        self.kind = kind
        self.held = False
        self.thrown = False
        self.hp = 3
        self.spin = 0.0

    def update(self, platforms):
        if self.held:
            return
        if self.thrown:
            self.rect.x += int(self.vx)
            self.rect.y += int(self.vy)
            self.vy += 0.5
            self.spin += self.vx * 0.02
            for plat in platforms:
                if self.rect.colliderect(plat) and self.vy > 0:
                    self.thrown = False
                    self.vy = 0
                    self.vx = 0
                    self.rect.bottom = plat.top
                    self.hp = 0
            if self.rect.y > S.GROUND_Y + 100:
                self.hp = 0
            if abs(self.vx) < 0.5 and abs(self.vy) < 0.5:
                self.thrown = False
        else:
            self.rect.y = self.home_y

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        if self.held or self.thrown:
            image = pygame.Surface(self.rect.size, pygame.SRCALPHA)
            pygame.draw.rect(image, self.color, (0, 0, self.rect.w, self.rect.h), border_radius=4)
            pygame.draw.rect(image, (255, 255, 255), (0, 0, self.rect.w, self.rect.h), 2, border_radius=4)
            image = pygame.transform.rotate(image, math.degrees(self.spin))
            pos = image.get_rect(center=body.center)
            surface.blit(image, pos)
            pygame.draw.circle(surface, S.COLOR_ACCENT, body.center, self.rect.w // 2 + 10, 2)
        else:
            pygame.draw.rect(surface, self.color, body, border_radius=4)
            pygame.draw.rect(surface, tuple(min(255, c + 50) for c in self.color), body, 2, border_radius=4)


def spawn_props(city):
    props = []
    rnd = random.Random(7)
    for b in city.buildings:
        if rnd.random() < 0.5:
            px = b.rect.x + 30 + rnd.randint(0, max(0, b.rect.w - 90))
            props.append(Prop(px, b.rect.y - 34, 34, 34, (150, 120, 80), "crate"))
    for i in range(14):
        x = 400 + i * 620 + rnd.randint(0, 120)
        props.append(Prop(x, S.GROUND_Y - 46, 74, 40, (190, 60, 60), "car"))
    return props


def spawn_clusters(city, count=60):
    clusters = []
    rnd = random.Random(13)
    for b in city.buildings:
        cx = b.rect.centerx
        cy = b.rect.y - 60
        clusters.append(Cluster(cx, cy))
        if rnd.random() < 0.4:
            clusters.append(Cluster(cx + rnd.randint(-60, 60), cy - 50))
    for i in range(count // 2):
        x = rnd.randint(200, city.world_w - 200)
        clusters.append(Cluster(x, S.GROUND_Y - rnd.randint(60, 260)))
    return clusters
