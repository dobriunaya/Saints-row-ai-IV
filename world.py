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


def make_skyline(world_w, seed, layer):
    rnd = random.Random(seed + layer * 77)
    surf = pygame.Surface((world_w, S.SCREEN_H), pygame.SRCALPHA)
    x = 0
    while x < world_w:
        w = rnd.randint(90, 220)
        h = rnd.randint(120, 380) - layer * 60
        h = max(80, h)
        shade = 20 + layer * 12
        color = (shade, shade - 8, shade + 30, 255 - layer * 40)
        pygame.draw.rect(surf, color, (x, S.GROUND_Y - h, w, h + 200))
        x += w + rnd.randint(8, 50)
    return surf


class Building:
    def __init__(self, rnd, x, w):
        self.rect = pygame.Rect(x, 0, w, 0)
        self.body_h = rnd.randint(160, 420)
        self.rect.height = self.body_h
        self.rect.y = S.GROUND_Y - self.body_h
        self.color = S.COLOR_BUILDING if rnd.random() < 0.7 else S.COLOR_BUILDING_DARK
        self.windows = []
        step_x = 34
        step_y = 42
        for wy in range(self.rect.y + 24, S.GROUND_Y - 30, step_y):
            for wx in range(self.rect.x + 14, self.rect.right - 24, step_x):
                r = rnd.random()
                if r < 0.35:
                    color = S.COLOR_WINDOW
                elif r < 0.5:
                    color = S.COLOR_WINDOW_LIT
                else:
                    continue
                self.windows.append((wx, wy, color))
        self.roof_edge = pygame.Rect(self.rect.x - 6, self.rect.y - 8, self.rect.w + 12, 10)

    def draw(self, surface, camera):
        body = camera.apply(self.rect)
        pygame.draw.rect(surface, self.color, body)
        pygame.draw.rect(surface, S.COLOR_ACCENT, body, 2)
        for wx, wy, color in self.windows:
            px, py = camera.apply_point(wx, wy)
            if -10 <= px <= S.SCREEN_W and -10 <= py <= S.SCREEN_H:
                pygame.draw.rect(surface, color, (px, py, 16, 20))
        edge = camera.apply(self.roof_edge)
        pygame.draw.rect(surface, S.COLOR_ACCENT, edge)


class City:
    def __init__(self, seed=S.CITY_SEED):
        self.rnd = random.Random(seed)
        self.world_w = S.WORLD_W
        self.buildings = []
        self.platforms = [pygame.Rect(0, S.GROUND_Y, self.world_w, 200)]
        x = 300
        gap_base = 150
        while x < self.world_w - 400:
            w = self.rnd.randint(180, 420)
            b = Building(self.rnd, x, w)
            self.buildings.append(b)
            self.platforms.append(b.roof_edge)
            gap = gap_base + self.rnd.randint(0, 160)
            x += w + gap
        self.world_w = x + 200
        self.sky1 = make_skyline(self.world_w, seed, 0)
        self.sky2 = make_skyline(self.world_w, seed, 1)

    def draw_background(self, surface, camera):
        for y in range(S.SCREEN_H):
            t = y / S.SCREEN_H
            color = (
                int(S.COLOR_BG_TOP[0] + (S.COLOR_BG_BOTTOM[0] - S.COLOR_BG_TOP[0]) * t),
                int(S.COLOR_BG_TOP[1] + (S.COLOR_BG_BOTTOM[1] - S.COLOR_BG_TOP[1]) * t),
                int(S.COLOR_BG_TOP[2] + (S.COLOR_BG_BOTTOM[2] - S.COLOR_BG_TOP[2]) * t),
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
            pygame.draw.line(surface, (90, 40, 150), (base, grid_y), (base + 40, S.SCREEN_H), 1)
        for gy in range(grid_y, S.SCREEN_H, 30):
            pygame.draw.line(surface, (70, 30, 120), (0, gy), (S.SCREEN_W, gy), 1)

    def draw(self, surface, camera):
        for b in self.buildings:
            b.draw(surface, camera)
        ground = camera.apply(self.platforms[0])
        pygame.draw.rect(surface, S.COLOR_GROUND, ground)
        pygame.draw.line(surface, S.COLOR_GROUND_LINE, (ground.x, ground.y), (ground.x + ground.w, ground.y), 4)
