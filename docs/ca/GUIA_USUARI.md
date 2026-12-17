# Krono Control — Guia d'usuari

[Torna al README](../../README.ca.md) · [English](../en/USER_GUIDE.md) · [Español](../es/GUIA_USUARIO.md)

## 1. Per a què serveix Krono Control?

Krono Control és una aplicació d'escriptori per a estudiants. Reuneix el control de faltes, l'horari diari i setmanal, les tasques i els exàmens, i les notes tipus post-it. Funciona sense connexió i desa la informació al teu ordinador.

![Finestra principal de Krono Control](../assets/screenshots/ca/overview.png)

## 2. Primera arrencada i configuració

1. Obre Krono Control. La configuració inicial inclou tres assignatures d'exemple; substitueix-les per les teves.
2. Entra a **Ajustos**.
3. Tria l'idioma de la interfície: català, castellà o anglès.
4. Tria com vols anomenar les assignatures (per exemple, Mòduls, Assignatures o Cursos).
5. Si vols, introdueix el centre, el curs/grup i el nom.
6. Configura les setmanes del curs, el límit de faltes en percentatge i la durada de cada classe.
7. Afegeix les assignatures: codi, nom, classes per setmana, hores totals opcionals i color.
8. Crea l'horari de dilluns a divendres afegint franges horàries i assignant una assignatura a cadascuna.

![Configuració inicial](../assets/screenshots/ca/settings.png)

Si deixes buides les hores totals d'una assignatura (Auto), l'aplicació les calcula amb classes per setmana × setmanes del curs × durada de classe. El nombre de classes setmanals s'actualitza segons l'horari que creïs.

## 3. Faltes

La secció Faltes mostra les hores d'absència, el percentatge consumit, una barra de progrés i el marge restant per a cada assignatura. Una fila GLOBAL mostra el total conjunt.

![Resum de faltes](../assets/screenshots/ca/attendance.png)

Els colors indiquen quant marge has consumit:
- Verd/blau: menys de la meitat del marge.
- Groc/taronja: la meitat o més.
- Vermell: 95 % o més, o queden menys de 0,9 punts percentuals per arribar al límit.

Fes servir els filtres per veure totes les faltes, només les no justificades o només les justificades.

Per afegir una falta:
1. Selecciona l'assignatura.
2. Tria la data.
3. Introdueix la quantitat en classes o hores.
4. Marca **Justif.** si correspon.
5. Afegeix una nota opcional i prem **Afegir**.

A sota del formulari, el **calendari de faltes** mostra els mesos amb faltes, agrupats per any. Passa el ratolí per un dia marcat per veure’n el resum, o fes clic per editar o esborrar. Blau és justificada, verd és injustificada i un dia partit té totes dues. També el pots filtrar per assignatura.

## 4. Horari

### Avui

La vista Avui mostra les classes del dia i el seu estat: quan comencen, si estan en curs i quan han acabat.

![Horari d'avui](../assets/screenshots/ca/timetable-today.png)

Al costat de cada classe:
- **Falta** registra una falta no justificada d'aquella classe.
- **Justif.** registra una falta justificada.
- Si ja hi ha una falta registrada, apareix l'etiqueta i un control per eliminar-la i desfer el registre.

Les tasques i els exàmens que vencen avui apareixen sota l'assignatura com a etiquetes. Prem-les per obrir la tasca corresponent.

### Setmana

La vista Setmana mostra l'horari de dilluns a divendres, les dates, destaca el dia actual i mostra les tasques associades a cada dia.

![Horari setmanal](../assets/screenshots/ca/timetable-week.png)

## 5. Tasques i exàmens

Escriu un títol, selecciona una assignatura, tria el tipus (Tasca o Examen), vincula-hi una nota si vols, indica la data i l'hora límit i prem **Afegir**.

![Tasques i exàmens](../assets/screenshots/ca/tasks.png)

- Prem el cercle per marcar un element com a completat. Els elements completats passen al final i es mostren atenuats.
- L'etiqueta d'estat indica el temps restant: verd (més de 24 hores), taronja (menys de 24 hores) i vermell (vençuda).
- Prem **+ Nota** per crear una nota vinculada o l'etiqueta de nota per obrir-ne una d'existent.

## 6. Notes

Filtra les notes per assignatura o selecciona **General** i prem **Nova nota**. Pots triar-ne el color, fixar una nota a dalt i vincular-la a una tasca.

![Notes](../assets/screenshots/ca/notes.png)

Prem una nota per obrir-la en una vista ampliada. Les notes llargues es retallen a la targeta, però es mostren completes a la vista ampliada.

### Format del text

| Escriu | Resultat |
|---|---|
| `**text**` | Negreta |
| `*text*` | Cursiva |
| `***text***` | Negreta i cursiva |
| `__text__` | Subratllat |
| `==text==` | Ressaltat |
| `- element` | Llista amb pics |
| `1. element` | Llista numerada |
| Tab o dos espais al començament | Sagnat (fins a 6 nivells) |
| `https://...` | Enllaç clicable |

## 7. Ajustos i plantilles d'horari

Ajustos conté els paràmetres inicials i altres opcions.

![Ajustos](../assets/screenshots/ca/settings.png)

- **Exportar plantilla:** desa un fitxer `.json` amb la configuració, les assignatures i l'horari. No inclou faltes, tasques ni notes. Serveix per compartir un horari.
- **Importar plantilla:** carrega un fitxer `.json` i **substitueix les dades actuals incloses a la plantilla**. Fes una còpia de seguretat abans.
- **Buidar horari:** deixa buides les franges horàries, però conserva les assignatures i les faltes.

![Importació i exportació de plantilles](../assets/screenshots/ca/templates.png)

## 8. Segon pla i notificacions (Windows)

A Windows, tancar la finestra principal amaga l'aplicació a la safata del sistema; no necessàriament tanca el programa. Selecciona la icona de la safata per tornar-la a obrir. Per sortir completament, fes clic dret a la icona i selecciona **Salir** (de moment el menú de la safata és en castellà).

Només es permet una instància. Si tornes a obrir l'aplicació mentre ja s'està executant, es mostrarà la finestra existent.

L'aplicació pot iniciar-se amb Windows en segon pla. Les notificacions de tasques s'envien quan falta menys d'un dia, menys d'una hora i quan venç el termini. Poden funcionar encara que la finestra principal estigui amagada.

### Actualitzacions

Obre **Ajustos → Cercar actualitzacions**, descarrega la versió nova i instal·la-la. Després d’actualitzar es mostren una vegada les novetats. Des de la 1.2.0 o anteriors, instal·la la versió nova a mà.

En finestres estretes el menú lateral només mostra icones.

## 9. Les teves dades i còpies de seguretat

Les dades es desen automàticament a `krono_data.json`, al costat de l'executable. Si aquesta carpeta no permet escriure-hi, l'aplicació utilitza `%APPDATA%\com.krono.control` a Windows.

L'indicador de la part inferior esquerra mostra si les dades s'han desat o si hi ha hagut un error de disc.

Per fer una còpia de seguretat:
1. Tanca completament l'aplicació.
2. Copia `krono_data.json` en un lloc segur.
3. Mantén la còpia en privat si conté informació personal.

Per restaurar-la, tanca l'aplicació i torna el fitxer a la carpeta de dades.

El format és compatible amb la versió anterior basada en Tauri, de manera que potser podràs reutilitzar un `krono_data.json` antic.

## 10. Consells

- La manera més ràpida de registrar una falta és **Horari → Avui**. La falta queda associada a aquella classe.
- Configura la durada real de les classes (per exemple, 50 minuts) perquè les faltes introduïdes per classes es converteixin correctament a hores.
- Consulta el marge restant a Faltes abans de decidir si faltes a una classe.
- Prem **Esc** per tancar finestres emergents i **Enter** per acceptar.

## 11. Preguntes freqüents

**Es perden les dades quan tanco l'aplicació?**  
No. Els canvis es desen automàticament.

**Necessita connexió a internet?**  
No. Només s’usa per buscar actualitzacions i les seves novetats.

**Puc canviar el nom “Mòduls” o “Assignatures”?**  
Sí. Canvia l'etiqueta de les assignatures a Ajustos.

**L'aplicació no s'obre quan hi faig doble clic.**  
Pot ser que ja s'estigui executant a la safata del sistema. Obre-la des de la icona de la safata.

**Es repeteix una notificació que no he vist?**  
Cada avís s'envia una vegada per tasca. Si canvies la data límit, els avisos es reactiven.
