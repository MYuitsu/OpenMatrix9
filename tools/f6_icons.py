"""Panel mode selectors, separate from the command catalogs."""
from icon_facets import artwork, edge, finished, orb, plane


def page():
    return (plane('M5 3H21L27 9V29H5Z', '#83918B')
            + plane('M5 3H21V9H27L5 24Z', '#AAB9B2')
            + plane('M21 3V9H27Z', '#E6EEEA')
            + edge('M10 13H22M10 18H22M10 23H18', '#273A36', 2.3))


MODES = {
    'General': finished(
        plane('M3 3H29V29H3Z', '#445050') + plane('M3 3H29L3 29Z', '#657472')
        + edge('M14 9H24M14 16H24M14 23H24', '#F0F5F3', 2.4)
        + '<circle cx="8.5" cy="9" r="2.55" fill="#EFC91C"/>'
          '<circle cx="8.5" cy="16" r="2.55" fill="#76E780"/>'
          '<circle cx="8.5" cy="23" r="2.55" fill="#72B9FF"/>'),
    'Materials': orb(16, 16, 13, 13, '#56CCC0'),
    'Report': finished(page()),
    'Surface': finished(
        plane('M5 5Q15 11 28 4L25 25Q15 31 4 24Z', '#31884B')
        + plane('M5 5Q11 8 17 7L12 27Q7 26 4 24Z', '#68C478')
        + edge('M5 15Q16 20 27 14M17 7L14 27', '#D6FFCA', 1.8)
        + ''.join(f'<circle cx="{x}" cy="{y}" r="2.25" fill="#E0FFDA"/>'
                  for x, y in [(5, 5), (28, 4), (25, 25), (4, 24)])),
    'TSplines': finished(plane('M2 7H16V11H11V26H7V11H2Z', '#E1E4DE')
                         + plane('M7 11H11V23L7 26Z', '#98A99A')
                         + edge('M28 9C24 6 18 7 18 12S28 15 28 21C28 26 21 27 17 23', '#9FF862', 4)),
    'User': orb(16, 9, 6.5, 6.5, '#D5D9D6') + finished(
        plane('M3 28Q3 18 12 17L16 21L20 17Q29 18 29 28Z', '#ABB3AE')
        + plane('M12 17L16 21L9 28H3Q3 18 12 17Z', '#E0E6E1')
        + plane('M20 17Q29 18 29 28H23Z', '#6F8580')),
}


def svg(key):
    mode = key.removeprefix('F6Mode')
    label = 'T-Splines' if mode == 'TSplines' else mode
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">\n'
            f'<title>F6 {label} mode</title>\n' + artwork('f6', key, MODES[mode]) + '\n</svg>\n')
