import pygame

SCREEN_W = 1280
SCREEN_H = 720
FPS = 60
VERSION = "1.6"
TITLE = "SAINTS ROW IV: 2D SIMULATION v{}".format(VERSION)
THEMES = ("winter", "classic")

WORLD_W = 9000
GROUND_Y = 640

GRAVITY = 0.9
MAX_FALL = 22

PLAYER_W = 34
PLAYER_H = 58
PLAYER_HP = 100
PLAYER_SPEED = 5.2
SPRINT_MULT = 2.1
JUMP_VEL = -16.5
MAX_JUMPS = 3
SLAM_VEL = 26
SLAM_RADIUS = 150
SLAM_DAMAGE = 45
TK_RANGE = 260
THROW_SPEED = 26
BLAST_COOLDOWN = 18
BLAST_DAMAGE = 22
BLAST_SPEED = 15
INVULN_FRAMES = 45

TROOPER_HP = 55
TROOPER_SPEED = 1.7
TROOPER_SHOOT_CD = 90
TROOPER_DAMAGE = 10
DRONE_HP = 30
DRONE_SPEED = 3.4
DRONE_DAMAGE = 14
WARDEN_HP = 420
WARDEN_SPEED = 2.6
WARDEN_DASH_SPEED = 14
WARDEN_DAMAGE = 18
WARDEN_KILLS = 10
WARDENS_BEFORE_FINALE = 3
ZINYAK_HP = 1500
ZINYAK_DAMAGE = 16
COLOR_ZINYAK = (150, 60, 220)
COLOR_ZINYAK_DARK = (90, 30, 140)

CLUSTER_VALUE = 1
CLUSTERS_PER_LEVEL = 50
LEVEL_HEAL = 25

COLOR_BG_TOP = (24, 10, 48)
COLOR_BG_BOTTOM = (88, 24, 120)
COLOR_GROUND = (30, 20, 55)
COLOR_GROUND_LINE = (170, 90, 255)
COLOR_BUILDING = (42, 28, 74)
COLOR_BUILDING_DARK = (30, 20, 55)
COLOR_WINDOW = (255, 210, 120)
COLOR_WINDOW_LIT = (120, 220, 255)
COLOR_SAINTS = (160, 40, 200)
COLOR_SAINTS_DARK = (90, 20, 130)
COLOR_SKIN = (240, 190, 150)
COLOR_ZIN = (70, 160, 90)
COLOR_ZIN_DARK = (40, 100, 60)
COLOR_DRONE = (110, 200, 230)
COLOR_WARDEN = (200, 40, 60)
COLOR_WARDEN_DARK = (120, 20, 40)
COLOR_CLUSTER = (120, 240, 255)
COLOR_BLAST = (140, 120, 255)
COLOR_ENEMY_SHOT = (255, 90, 90)
COLOR_HP = (230, 60, 60)
COLOR_HP_BACK = (60, 20, 20)
COLOR_ENERGY = (120, 240, 255)
COLOR_TEXT = (240, 230, 255)
COLOR_ACCENT = (200, 120, 255)
COLOR_UI_PANEL = (20, 10, 40)

CITY_SEED = 20130820

WINTER = {
    "sky_top": (14, 22, 44),
    "sky_bottom": (72, 104, 148),
    "ground": (222, 232, 244),
    "ground_line": (150, 195, 235),
    "building": (52, 58, 82),
    "building_dark": (40, 44, 66),
    "window": (255, 214, 130),
    "window_lit": (130, 200, 255),
    "edge": (200, 225, 250),
    "grid": (110, 150, 200),
    "grid2": (90, 125, 175),
    "skyline1": (26, 34, 58),
    "skyline2": (38, 48, 76),
    "snow_roof": (240, 246, 255),
}

CLASSIC = {
    "sky_top": COLOR_BG_TOP,
    "sky_bottom": COLOR_BG_BOTTOM,
    "ground": COLOR_GROUND,
    "ground_line": COLOR_GROUND_LINE,
    "building": COLOR_BUILDING,
    "building_dark": COLOR_BUILDING_DARK,
    "window": COLOR_WINDOW,
    "window_lit": COLOR_WINDOW_LIT,
    "edge": COLOR_ACCENT,
    "grid": (90, 40, 150),
    "grid2": (70, 30, 120),
    "skyline1": (20, 12, 42),
    "skyline2": (32, 20, 54),
    "snow_roof": COLOR_ACCENT,
}


def get_font(size):
    name = (
        pygame.font.match_font("dejavusans")
        or pygame.font.match_font("freesans")
    )
    if name is None:
        return pygame.font.Font(None, size)
    return pygame.font.Font(name, size)
