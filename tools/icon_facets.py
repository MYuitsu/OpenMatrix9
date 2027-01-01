"""Flat planes for the authored Lamynus SVG catalogs. No runtime dependencies.

The catalogs supply command geometry, color roles and drawing order. A filled
contour is a sheet, an open path is a rail or construction mark. Silhouettes
with explicit projected faces (boxes, stones, rings etc.) use finished().
"""
import re
from xml.etree import ElementTree as ET


def palette(svg):
    return sorted(set(re.findall(r'#[0-9a-fA-F]{6}\b', svg)))


def mix(a, b, amount):
    def rgb(c):
        if len(c) == 4:
            c = '#' + ''.join(ch * 2 for ch in c[1:])
        return bytes.fromhex(c[1:])

    return '#' + bytes(round(x + (y - x) * amount)
                       for x, y in zip(rgb(a), rgb(b))).hex().upper()


def finished(body):
    """Mark a hand shaded component so that its edges stay untouched."""
    return '<g data-finished="1" stroke-linecap="round" stroke-linejoin="round">' + body + '</g>'


def plane(d, color):
    return f'<path d="{d}" fill="{color}"/>'


def edge(d, color, width=1.5):
    return f'<path d="{d}" stroke="{color}" stroke-width="{width}" fill="none"/>'


# Dark, lit and edge colors, including the six sampled Matrix 9 families.
# The darker values keep white constructions legible on top of the material.
TONES = {
    '#A668D1': ('#713496', '#A163CC', '#CA95F1'),
    '#5FCB62': ('#0C7F0E', '#32BE3A', '#7FDA83'),
    '#FF5B05': ('#BC3100', '#FF4E00', '#FF9575'),
    '#D92D32': ('#930000', '#D92D32', '#FF9B9F'),
    '#7CB8F5': ('#0081C0', '#56B2E4', '#C9EEFF'),
    '#3E88C8': ('#165996', '#3E88C8', '#7CB8F5'),
    '#FFB5A2': ('#814949', '#C97A70', '#FFB5A2'),
    '#59CBE8': ('#156B8A', '#2CA1C1', '#83E3F7'),
    '#80A9E8': ('#315EA8', '#558CD4', '#A6D1FF'),
    '#4260FF': ('#263C9A', '#4260FF', '#9ABFFF'),
    '#59C5C5': ('#146868', '#35AAAA', '#99F6EF'),
    '#C655A3': ('#92236D', '#C655A3', '#F6C3E6'),
    '#F2793A': ('#AF4709', '#F2793A', '#FFC88E'),
    '#FFFFFF': ('#677B90', '#A8BDCF', '#FFFFFF'),
}


def tones(color):
    if color.upper() in TONES:
        return TONES[color.upper()]
    return (mix(color, '#13142D', .38), color, mix(color, '#FFFFFF', .34))


def orb(x, y, rx, ry, color):
    dark, mid, light = tones(color)
    # Three nested curved areas, with a small specular facet towards the light.
    return finished(
        f'<g transform="translate({x} {y}) scale({rx / 12:g} {ry / 12:g})">'
        f'<circle r="12" fill="{dark}" stroke="{light}" stroke-width="1.1"/>'
        + plane('M-12 0A12 12 0 0 1 7.7-9.2C13 2 1 11-9.5 7.3A12 12 0 0 1-12 0Z', mid)
        + plane('M-11-2Q-8-12 2-11Q-1-5-11-2Z', light)
        + edge('M-7-5Q-5-8-2-8.7', '#FFFFFF', 1.6) + '</g>')


def _panel(node, group, clip_id):
    """Split inside the contour's own bounds, including rotated/scaled marks."""
    fill = node.get('fill')
    stroke = node.get('stroke', fill)
    opacity = float(node.get('fill-opacity', '1'))
    color = fill
    if group in ('cutters', 'settings', 'render', 'gems', 'tools') and stroke != '#FFFFFF':
        color = stroke
    if group == 'core' and stroke == '#80A9E8':
        color = stroke
    dark, mid, light = tones(color)
    if opacity <= .13:
        # Underlying plane or ghost object. Keep the selection brighter.
        mid = mix(dark, mid, .42)
        light = color
    if color != stroke or group == 'toolbar':
        light = stroke
    if group == 'surface' and color != '#FFFFFF':
        split = 'M0 0H.68Q.43 .52 .74 1H0Z'
    elif group in ('subd', 'builder', 'settings', 'cutters'):
        split = 'M0 0H.67L.48 .63 .1 1H0Z'
    else:
        split = 'M0 0H1L0 1Z'
    path = ET.Element(node.tag, {k: v for k, v in node.attrib.items()
                                if k not in ('stroke', 'stroke-width', 'fill-opacity', 'fill', 'transform')})
    if path.tag == 'path' and path.get('d', '').count('M') > 1:
        path.set('fill-rule', 'evenodd')
    layer = ET.Element('g')
    if node.get('transform'):
        layer.set('transform', node.get('transform'))
    clip = ET.SubElement(layer, 'clipPath', id=clip_id, clipPathUnits='objectBoundingBox')
    ET.SubElement(clip, 'path', d=split)
    ET.SubElement(layer, path.tag, path.attrib, fill=dark)
    ET.SubElement(layer, path.tag, {**path.attrib, 'fill': mid, 'clip-path': f'url(#{clip_id})'})
    if 'stroke' in node.attrib:
        width = min(1.6, float(node.get('stroke-width', '1.5')) * .72)
        ET.SubElement(layer, path.tag, {**path.attrib, 'fill': 'none', 'stroke': light,
                                       'stroke-width': f'{width:.2g}'})
    return layer


def artwork(group, key, geometry):
    """Apply the same material, handles and line hierarchy in icons and sheets."""
    root = ET.fromstring('<g stroke-linejoin="round" stroke-linecap="round">' + geometry + '</g>')
    prefix = key.replace(' ', '')
    index = 0

    def paint(parent):
        nonlocal index
        for i, node in enumerate(parent):
            if node.tag == 'g':
                if not node.attrib.pop('data-finished', None):
                    paint(node)
                continue
            if node.tag not in ('circle', 'ellipse', 'rect', 'path', 'polygon'):
                continue
            fill = node.get('fill', 'none')
            stroke = node.get('stroke', '')
            width = float(node.get('stroke-width', '1'))
            if node.tag == 'circle' and fill.startswith('#') and float(node.get('r')) <= 5:
                radius = float(node.get('r'))
                if group == 'core' and fill == '#80A9E8' and radius > 3:
                    # White rim and a blue face keep the target visible on both
                    # a white construction line and the blue Snaps toolbar.
                    node.set('stroke', '#D5E7FF')
                    node.set('stroke-width', '1.3')
                    node.set('fill', '#558CD4')
                elif radius <= 3:
                    node.set('r', f'{min(3, radius * 1.14):.3g}')
                node.attrib.pop('fill-opacity', None)
                continue
            if node.tag == 'circle' and float(node.get('r')) <= 3:
                # Solid grips on top of the working curve.
                node.set('r', f"{min(3, float(node.get('r')) * 1.14):.3g}")
                continue
            if fill.startswith('#'):
                index += 1
                parent[i] = _panel(node, group, f'{prefix}-p{index}')
                continue
            if not stroke.startswith('#') or node.get('stroke-dasharray'):
                continue
            if group == 'curve' and stroke == '#FFFF05':
                node.set('stroke', '#FFFF00')
                node.set('stroke-width', f'{width * 1.23:.3g}')
            elif width >= 2.2:
                node.set('stroke-width', f'{width * (1.19 if width < 4 else 1):.3g}')
            elif width <= 1.8:
                node.set('stroke-width', f'{width + .18:.3g}')
            if (group == 'builder' and stroke in ('#D92D32', '#C82623', '#FF6065') and width >= 2.6
                    or group == 'tools' and stroke == '#4260FF' and width >= 2.4):
                # A rounded wire cross section for the interwoven bands.
                band = ET.Element('g')
                ET.SubElement(band, node.tag, {**node.attrib, 'stroke-width': f'{width * 1.52:.3g}'})
                ET.SubElement(band, node.tag, {**node.attrib, 'stroke-width': '1.4',
                                               'stroke': mix(stroke, '#FFFFFF', .44)})
                parent[i] = band
    paint(root)
    return ET.tostring(root, encoding='unicode')


def toolbar_svg(key, geometry):
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">\n'
            + artwork('toolbar', key, geometry) + '\n</svg>\n')
