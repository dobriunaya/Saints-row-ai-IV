import pygame

import settings as S


class Hud:
    def __init__(self):
        self.font_big = S.get_font(52)
        self.font_mid = S.get_font(30)
        self.font_small = S.get_font(20)
        self.font_tiny = S.get_font(16)

    def text(self, surface, font, txt, x, y, color=S.COLOR_TEXT, center=False, shadow=True):
        img = font.render(txt, True, color)
        rect = img.get_rect()
        if center:
            rect.center = (x, y)
        else:
            rect.topleft = (x, y)
        if shadow:
            sh = font.render(txt, True, (10, 5, 20))
            surface.blit(sh, rect.move(2, 2))
        surface.blit(img, rect)
        return rect

    def bar(self, surface, x, y, w, h, frac, color, back=S.COLOR_HP_BACK):
        pygame.draw.rect(surface, back, (x, y, w, h), border_radius=4)
        pygame.draw.rect(surface, color, (x, y, w * max(0, min(1, frac)), h), border_radius=4)
        pygame.draw.rect(surface, (240, 240, 255), (x, y, w, h), 2, border_radius=4)

    def format_time(self, time_frames):
        seconds = time_frames // S.FPS
        return f"{seconds // 60}:{seconds % 60:02d}"

    def draw_game(self, surface, player, clusters, level, kills, warden, announce, announce_t, time_frames=0):
        panel = pygame.Rect(12, 12, 340, 92)
        pygame.draw.rect(surface, (15, 8, 35), panel, border_radius=8)
        pygame.draw.rect(surface, S.COLOR_ACCENT, panel, 2, border_radius=8)
        self.text(surface, self.font_small, "ЗДОРОВЬЕ", 28, 22, S.COLOR_HP)
        self.bar(surface, 130, 26, 200, 14, player.hp / player.max_hp, S.COLOR_HP)
        self.text(surface, self.font_small, "КЛАСТЕРЫ", 28, 48, S.COLOR_CLUSTER)
        self.bar(surface, 130, 52, 200, 14, (clusters % S.CLUSTERS_PER_LEVEL) / S.CLUSTERS_PER_LEVEL, S.COLOR_CLUSTER)
        self.text(surface, self.font_tiny, f"Уровень {level}   Кластеры: {clusters}   Убито: {kills}", 28, 76, S.COLOR_ACCENT)
        clock_panel = pygame.Rect(S.SCREEN_W - 172, 12, 160, 40)
        pygame.draw.rect(surface, (15, 8, 35), clock_panel, border_radius=8)
        pygame.draw.rect(surface, S.COLOR_ACCENT, clock_panel, 2, border_radius=8)
        self.text(surface, self.font_mid, self.format_time(time_frames), S.SCREEN_W - 92, 32, S.COLOR_ENERGY, center=True)
        if warden:
            warden.draw(surface)
            self.text(surface, self.font_small, "ВОРДЕН", S.SCREEN_W // 2, 62, (255, 120, 120), center=True)
        if announce_t > 0:
            k = min(1, announce_t / 30)
            self.text(surface, self.font_big, announce, S.SCREEN_W // 2, 140, S.COLOR_ACCENT, center=True)
        hints = "WASD/стрелки — бег и прыжки   Shift — супербег   S в воздухе — удар о землю"
        hints2 = "ЛКМ — бласт   E — телекинез (схватить/бросить)   ESC — пауза"
        self.text(surface, self.font_tiny, hints, S.SCREEN_W // 2, S.SCREEN_H - 44, (200, 180, 230), center=True)
        self.text(surface, self.font_tiny, hints2, S.SCREEN_W // 2, S.SCREEN_H - 24, (200, 180, 230), center=True)

    def draw_menu(self, surface, theme="winter"):
        overlay = pygame.Surface((S.SCREEN_W, S.SCREEN_H), pygame.SRCALPHA)
        overlay.fill((10, 15, 30, 180) if theme == "winter" else (10, 5, 25, 180))
        surface.blit(overlay, (0, 0))
        self.text(surface, self.font_big, "SAINTS ROW IV", S.SCREEN_W // 2, 170, S.COLOR_SAINTS, center=True)
        subtitle = "ЗИМНИЙ СТИЛПОРТ" if theme == "winter" else "2D СИМУЛЯЦИЯ СТИЛПОРТА"
        color = (160, 210, 255) if theme == "winter" else S.COLOR_ACCENT
        self.text(surface, self.font_mid, subtitle, S.SCREEN_W // 2, 235, color, center=True)
        sel_w = "> ЗИМА <" if theme == "winter" else "  ЗИМА  "
        sel_c = "> КЛАССИКА <" if theme == "classic" else "  КЛАССИКА  "
        self.text(surface, self.font_small, f"1) {sel_w}    2) {sel_c}", S.SCREEN_W // 2, 305, (220, 220, 240), center=True)
        self.text(surface, self.font_small, "ENTER — начать   ESC — выход", S.SCREEN_W // 2, 360, S.COLOR_TEXT, center=True)
        lines = [
            "Суперсилы: Shift — супербег, W×3 — тройной прыжок,",
            "S в воздухе — удар о землю, ЛКМ — бласт, E — телекинез.",
            "Собирай кластеры данных и зачищай город от зинов.",
            "Каждые 10 убийств приходит Ворден.",
            "Победи 3 Ворденов — и явится сам Зиньяк.",
        ]
        for i, line in enumerate(lines):
            self.text(surface, self.font_tiny, line, S.SCREEN_W // 2, 440 + i * 30, (200, 185, 235), center=True)
        self.text(surface, self.font_tiny, f"v{S.VERSION}", S.SCREEN_W - 60, S.SCREEN_H - 30, (150, 140, 180), center=True)

    def draw_pause(self, surface):
        overlay = pygame.Surface((S.SCREEN_W, S.SCREEN_H), pygame.SRCALPHA)
        overlay.fill((10, 5, 25, 160))
        surface.blit(overlay, (0, 0))
        self.text(surface, self.font_big, "ПАУЗА", S.SCREEN_W // 2, 300, S.COLOR_ACCENT, center=True)
        self.text(surface, self.font_small, "ESC — продолжить   R — заново", S.SCREEN_W // 2, 380, S.COLOR_TEXT, center=True)

    def draw_game_over(self, surface, clusters, kills, time_frames=0):
        overlay = pygame.Surface((S.SCREEN_W, S.SCREEN_H), pygame.SRCALPHA)
        overlay.fill((30, 5, 15, 200))
        surface.blit(overlay, (0, 0))
        self.text(surface, self.font_big, "СИМУЛЯЦИЯ ПРОВАЛЕНА", S.SCREEN_W // 2, 260, (255, 90, 90), center=True)
        self.text(surface, self.font_small, f"Время в симуляции: {self.format_time(time_frames)}", S.SCREEN_W // 2, 320, S.COLOR_ENERGY, center=True)
        self.text(surface, self.font_small, f"Кластеры: {clusters}   Убито врагов: {kills}", S.SCREEN_W // 2, 360, S.COLOR_TEXT, center=True)
        self.text(surface, self.font_small, "ENTER — заново   ESC — меню", S.SCREEN_W // 2, 420, S.COLOR_ACCENT, center=True)

    def draw_victory(self, surface, clusters, kills, time_frames=0):
        overlay = pygame.Surface((S.SCREEN_W, S.SCREEN_H), pygame.SRCALPHA)
        overlay.fill((25, 5, 45, 200))
        surface.blit(overlay, (0, 0))
        self.text(surface, self.font_big, "ЗИНЬЯК ПОВЕРЖЕН!", S.SCREEN_W // 2, 180, S.COLOR_ZINYAK, center=True)
        lines = [
            "Босс в силовой броне сокрушил Зиньяка",
            "и стал новым императором Зинов.",
            "",
            "Хорошая концовка: технология времени Зинов",
            "вернет Землю из разрушения.",
        ]
        for i, line in enumerate(lines):
            self.text(surface, self.font_small, line, S.SCREEN_W // 2, 250 + i * 34, (225, 205, 255), center=True)
        self.text(surface, self.font_mid, "SAINTS ROW IV — ПРОЙДЕНО!", S.SCREEN_W // 2, 450, (255, 220, 120), center=True)
        self.text(surface, self.font_small, f"Время: {self.format_time(time_frames)}   Кластеры: {clusters}   Убито: {kills}", S.SCREEN_W // 2, 505, S.COLOR_ENERGY, center=True)
        self.text(surface, self.font_small, "ENTER — новая симуляция   ESC — меню", S.SCREEN_W // 2, 560, S.COLOR_ACCENT, center=True)
