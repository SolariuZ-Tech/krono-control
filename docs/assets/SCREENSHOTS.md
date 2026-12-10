# Screenshot and image guide

This repository's Markdown files use relative image paths. Keep screenshots inside `docs/assets/` so they render on GitHub in the README and all language guides.

## Suggested folder layout

```text
docs/
└── assets/
    ├── krono-logo.png
    └── screenshots/
        ├── overview.png
        ├── attendance.png
        ├── timetable-today.png
        ├── timetable-week.png
        ├── tasks.png
        ├── notes.png
        ├── settings.png
        └── templates.png
```

## Add a screenshot

1. Capture the relevant application window.
2. Crop out unrelated desktop content and personal information.
3. Save the image in `docs/assets/screenshots/` using the matching filename above.
4. Keep the Markdown image line in place. GitHub will render the image once the file exists.
5. If you use another filename, update the image path in `README.md`, `README.es.md`, `README.ca.md` and the three user guides.

Example Markdown:

```md
![Attendance overview](docs/assets/screenshots/attendance.png)
```

From a guide located in `docs/en/`, use the relative path:

```md
![Attendance overview](../assets/screenshots/attendance.png)
```

## Recommended image practices

- Prefer PNG for crisp UI screenshots; WebP is suitable when file size matters.
- Use consistent window size and scaling across screenshots.
- Use a readable resolution (for example, 1440 × 900 or similar).
- Avoid including names, school details, real tasks, personal notes or other private data. Use sample data.
- Add a short caption below each image explaining what the user should notice.
- Keep screenshots current after significant UI changes.

## Screenshot checklist

- [ ] Application overview
- [ ] Attendance summary and filters
- [ ] Add/edit absence workflow
- [ ] Today's timetable
- [ ] Weekly timetable
- [ ] Create/complete assignment or exam
- [ ] Notes and text formatting
- [ ] Settings and subject setup
- [ ] Export timetable template
- [ ] Import template warning / confirmation
- [ ] System tray and notification (Windows), if documenting these behaviours

Do not commit empty placeholder image files. The Markdown references are intentional placeholders until real screenshots are added.
