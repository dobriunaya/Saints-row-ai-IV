import math
import random

import pygame

import settings as S


class Camera:
    def __init__(self, world_w):
        self.x = 0
        self.y = 0
        self.world_w = world_w

    def apply(self, rect):
        return rect.move(-self.x, -self.y)

    def apply_point(self, x, y):
        return x - self.x, y - self.y

    def update(self, target):
        self.x = target.centerx - S.SCREEN_W // 2
        self.x = max(0, min(self.world_w - S.SCREEN_W, self.x))


class Snow:
    def __init__(self, count=140):
        self.flakes = []
        for _ in range(count):
            self.flakes.append(
                {
                    "x": random.uniform(0, S.SCREEN_W),
                    "y": random.uniform(0, S.SCREEN_H),
                    "vx": random.uniform(-0.4, 0.8),
                    "vy": random.uniform(1.2, 3.2),
                    "r": random.randint(1, 3),
                    "ph": random.uniform(0, 6.28),
                    "depth": random.uniform(0.2, 1.0),
                }
            )

    def update(self, camera_dx=0.0):
        for f in self.flakes:
            f["ph"] += 0.03
            f["x"] += f["vx"] + f["depth"] * 0.5 - camera_dx * f["depth"] * 0.12
            f["y"] += f["vy"] * (0.4 + f["depth"])
            if f["y"] > S.SCREEN_H:
                f["y"] = -4
                f["x"] = random.uniform(0, S.SCREEN_W)
            f["x"] %= S.SCREEN_W + 8

    def draw(self, surface):
        for f in self.flakes:
            sway = math.sin(f["ph"]) * f["depth"] * 1.5
            x = int((f["x"] + sway) % (S.SCREEN_W + 8))
            pygame.draw.circle(surface, (235, 244, 255), (x, int(f["y"])), f["r"])


def make_skyline(world_w, seed, layer, palette):
    rnd = random.Random(seed + layer * 77)
    surf = pygame.Surface((world_w, S.SCREEN_H), pygame.SRCALPHA)
    x = 0
    base = palette["skyline1"] if layer == 0 else palette["skyline2"]
    while x < world_w:
        w = rnd.randint(90, 220)
        h = rnd.randint(120, 380) - layer * 60
        h = max(80, h)
        color = (base[0], base[1], base[2], 255 - layer * 40)
        pygame.draw.rect(surf, color, (x, S.GROUND_Y - h, w, h + 200))
        if layer == 1:
            pygame.draw.rect(surf, palette["snow_roof"] + (200,), (x, S.GROUND_Y - h, w, 6))
        x += w + rnd.randint(8, 50)
    return surf


class Building:
    def __init__(self, rnd, x, w, theme):
        self.theme = theme
        pal = S.WINTER if theme == "winter" else S.CLASSIC
        self.rect = pygame.Rect(x, 0, w, 0)
        self.body_h = rnd.randint(160, 420)
        self.rect.height = self.body_h
        self.rect.y = S.GROUND_Y - self.body_h
        self.color = pal["building"] if rnd.random() < 0.7 else pal["building_dark"]
        self.edge_color = pal["edge"]
        self.roof_color = pal["snow_roof"]
        self.windows = []
        step_x = 34
        step_y = 42
        for wy in range(self.rect.y + 24, S.GROUND_Y - 30, step_y):
            for wx in range(self.rect.x + 14, self.rect.right - 24, step_x):
                r = rnd.random()
                if r < 0.35:
                    color = pal["window"]
                elif r < 0.5:
                    color = pal["window_lit"]
                else:
                    continue
                self.windows.append((wx, wy, color))
        self.roof_edge = pygame.Rect(self.rect.x - 6, self.rect.y - 8, self.rect.w + 12, 10)

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        pygame.draw.rect(surface, self.color, body)
        pygame.draw.rect(surface, self.edge_color, body, 2)
        for wx, wy, color in self.windows:
            px, py = camera.apply_point(wx, wy)
            if -10 <= px <= S.SCREEN_W and -10 <= py <= S.SCREEN_H:
                pygame.draw.rect(surface, color, (px, py, 16, 20))
        edge = camera.apply(self.roof_edge)
        pygame.draw.rect(surface, self.edge_color, edge)
        if self.theme == "winter":
            cap = edge.move(0, -5).inflate(0, 5)
            pygame.draw.rect(surface, self.roof_color, cap)


class City:
    def __init__(self, seed=S.CITY_SEED, theme="winter"):
        self.theme = theme
        self.pal = S.WINTER if theme == "winter" else S.CLASSIC
        self.rnd = random.Random(seed)
        self.world_w = S.WORLD_W
        self.buildings = []
        self.platforms = [pygame.Rect(0, S.GROUND_Y, self.world_w, 200)]
        x = 300
        gap_base = 150
        while x < self.world_w - 400:
            w = self.rnd.randint(180, 420)
            b = Building(self.rnd, x, w, self.theme)
            self.buildings.append(b)
            self.platforms.append(b.roof_edge)
            gap = gap_base + self.rnd.randint(0, 160)
            x += w + gap
        self.world_w = x + 200
        self.sky1 = make_skyline(self.world_w, seed, 0, self.pal)
        self.sky2 = make_skyline(self.world_w, seed, 1, self.pal)

    def draw_background(self, surface, camera):
        pal = self.pal
        for y in range(S.SCREEN_H):
            t = y / S.SCREEN_H
            color = (
                int(pal["sky_top"][0] + (pal["sky_bottom"][0] - pal["sky_top"][0]) * t),
                int(pal["sky_top"][1] + (pal["sky_bottom"][1] - pal["sky_top"][1]) * t),
                int(pal["sky_top"][2] + (pal["sky_bottom"][2] - pal["sky_top"][2]) * t),
            )
            pygame.draw.line(surface, color, (0, y), (S.SCREEN_W, y))
        offset1 = -camera.x * 0.3
        offset2 = -camera.x * 0.6
        surface.blit(self.sky1, (offset1 % self.world_w - self.world_w, 0))
        surface.blit(self.sky1, (offset1 % self.world_w, 0))
        surface.blit(self.sky2, (offset2 % self.world_w - self.world_w, 0))
        surface.blit(self.sky2, (offset2 % self.world_w, 0))
        grid_y = S.GROUND_Y + 40
        for gx in range(0, S.SCREEN_W + 60, 60):
            base = int(gx - camera.x % 60)
            pygame.draw.line(surface, pal["grid"], (base, grid_y), (base + 40, S.SCREEN_H), 1)
        for gy in range(grid_y, S.SCREEN_H, 30):
            pygame.draw.line(surface, pal["grid2"], (0, gy), (S.SCREEN_W, gy), 1)

    def draw(self, surface, camera):
        for b in self.buildings:
            b.draw(surface, camera)
        ground = camera.apply(self.platforms[0])
        pygame.draw.rect(surface, self.pal["ground"], ground)
        pygame.draw.line(
            surface,
            self.pal["ground_line"],
            (ground.x, ground.y),
            (ground.x + ground.w, ground.y),
            4,
        )
        if self.theme == "winter":
            rnd = random.Random(99)
            for gx in range(0, self.world_w, 90):
                px = gx - camera.x
                if -80 <= px <= S.SCREEN_W:
                    h = rnd.randint(6, 14)
                    pygame.draw.ellipse(
                        surface,
                        self.pal["snow_roof"],
                        (px, ground.y - h // 2, rnd.randint(30, 70), h),
                    )
