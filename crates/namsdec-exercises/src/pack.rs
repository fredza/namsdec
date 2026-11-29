//! Les séries d'exercices venues d'ailleurs : un fichier JSON, chargé au
//! démarrage.
//!
//! Comme un thème, une série est de la donnée et rien d'autre : du texte
//! et des programmes en assembleur. Rien n'y est exécuté à l'ouverture —
//! le programme d'un exercice ne tourne que si on le charge dans
//! l'éditeur et qu'on appuie sur Exécuter, comme celui qu'on aurait tapé
//! soi-même.
//!
//! Le format, aussi court que possible :
//!
//! ```json
//! {
//!   "id": "mes-exos",
//!   "name": "Mes exercices",
//!   "exercises": [
//!     {
//!       "id": "echange",
//!       "title": "Échanger deux registres",
//!       "description": { "fr": "Sans passer par un troisième.", "en": "Without a third one." },
//!       "code": "BITS 64\nsection .text\n    xor rax, rbx\n    hlt\n",
//!       "goal": ["rax == 2", "rbx == 1"],
//!       "par": 6,
//!       "level": "practice"
//!     }
//!   ]
//! }
//! ```
//!
//! `level` range l'exercice dans un palier — « discovery », « practice »,
//! « structures », « mastery » —, et le parcours les traverse dans cet
//! ordre.
//!
//! `solution` est le programme complet, celui qui atteint le but. Le
//! `code`, lui, est celui qu'on donne à l'élève : il lui manque ce
//! qu'on vient apprendre à écrire, marqué par une ligne
//! « ; À FAIRE : … ». Les deux ensemble permettent à namsdec de
//! VÉRIFIER l'exercice — la solution doit atteindre le but, le départ
//! ne doit pas l'atteindre — et de montrer la réponse à qui la demande.
//!
//! `hint` est un coup de pouce, entre la consigne et la solution : il
//! dit où chercher sans dire quoi écrire. Facultatif — namsdec en
//! calcule un tout seul quand le trou demande des instructions que le
//! tampon n'a pas encore.
//!
//! `theorie` est ce qu'il faut avoir compris AVANT de s'y mettre : la
//! mécanique sur laquelle l'exercice repose, et non l'exercice
//! lui-même. Elle cite entre accents graves les mots qui ont une fiche,
//! et l'interface en fait des renvois.
//!
//! Elle **se lit en pages** : une chaîne fait une page, une liste de
//! chaînes fait autant de pages qu'on tourne dans la fenêtre. C'est ce
//! qui lui permet d'être complète sans demander de défiler — chaque
//! page tient sous les yeux, et la théorie entière n'a plus de limite.
//!
//! ```json
//! "theorie": {
//!   "fr": ["Un registre tient 64 bits…", "Les quatre largeurs…"],
//!   "en": ["A register holds 64 bits…", "The four widths…"]
//! }
//! ```
//!
//! `par` est le budget : le nombre d'instructions exécutées qu'il faut
//! tenir. Facultatif lui aussi — il n'a de sens qu'avec un but.
//!
//! `goal` est facultatif : les conditions — la grammaire des points
//! d'arrêt, **tout en hexadécimal** — que l'état du processeur doit
//! vérifier pour que l'exercice soit réussi. Sans lui, l'exercice se
//! regarde ; avec lui, namsdec dit « atteint » ou « pas encore » au lieu
//! de laisser vérifier à l'œil.
//!
//! `question` et `answer` font un exercice de **lecture** : le programme
//! est donné complet, et il s'agit de dire ce qu'il fait AVANT de
//! l'exécuter.
//!
//! ```json
//! "question": { "fr": "Que vaut RAX à l'arrêt ?", "en": "What is RAX at halt?" },
//! "answer": "rax == 0x20"
//! ```
//!
//! La réponse s'écrit comme une condition, de la même grammaire que
//! `goal` : ce qui est à gauche du `==` dit ce qu'on interroge, ce qui
//! est à droite est la réponse. Celui qui répond l'écrit comme il veut —
//! « 32 », « 0x20 », « 20h », « 0b100000 » sont la même réponse. Les
//! deux champs vont ensemble : l'un sans l'autre est ignoré.
//!
//! Un titre ou un énoncé s'écrit au choix en texte simple — le même dans
//! les deux langues — ou en objet `{ "fr": …, "en": … }`. Traduire est un
//! travail ; ne pas le faire ne doit pas empêcher d'écrire une série.

use std::path::Path;

use serde::Deserialize;
use thiserror::Error;

use crate::{Exercise, Level, Pack, Question, Text, Theorie};

/// `Display` en anglais, comme les autres erreurs des crates métier : la
/// traduction se fait dans l'interface.
#[derive(Debug, Error)]
pub enum PackError {
    #[error("cannot read the exercise file: {0}")]
    Io(#[from] std::io::Error),
    #[error("this is not a valid exercise file: {0}")]
    Format(#[from] serde_json::Error),
    #[error("the identifier must be made of letters, digits or dashes: {0}")]
    BadId(String),
    #[error("the pack has no exercise")]
    Empty,
    #[error("the exercise {0} has no code")]
    NoCode(String),
    #[error("two exercises share the identifier {0}")]
    DuplicateId(String),
}

/// Un texte du fichier : une chaîne, ou un objet par langue.
#[derive(Deserialize)]
#[serde(untagged)]
enum TextField {
    Same(String),
    PerLanguage { fr: String, en: String },
}

impl From<TextField> for Text {
    fn from(field: TextField) -> Self {
        match field {
            TextField::Same(text) => Text::same(&text),
            TextField::PerLanguage { fr, en } => Text { fr, en },
        }
    }
}

/// Les pages d'une théorie, telles qu'on les écrit : une chaîne pour
/// une page, une liste pour plusieurs.
///
/// Les deux formes coexistent parce que les deux sont justes. Une
/// mécanique d'une idée tient en une page et n'a pas à être mise dans
/// une liste d'un élément ; la structure d'un registre en demande
/// quatre. Et une série écrite avant que les pages existent se lit sans
/// rien changer.
#[derive(Deserialize)]
#[serde(untagged)]
enum PagesField {
    Une(String),
    Plusieurs(Vec<String>),
}

impl PagesField {
    fn pages(self) -> Vec<String> {
        match self {
            PagesField::Une(texte) => vec![texte],
            PagesField::Plusieurs(pages) => pages,
        }
    }
}

/// Une théorie du fichier : des pages, les mêmes dans les deux langues
/// ou une suite par langue.
#[derive(Deserialize)]
#[serde(untagged)]
enum TheorieField {
    Same(PagesField),
    PerLanguage { fr: PagesField, en: PagesField },
}

impl From<TheorieField> for Theorie {
    fn from(field: TheorieField) -> Self {
        match field {
            TheorieField::Same(pages) => {
                let pages = pages.pages();
                Theorie {
                    fr: pages.clone(),
                    en: pages,
                }
            }
            TheorieField::PerLanguage { fr, en } => Theorie {
                fr: fr.pages(),
                en: en.pages(),
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExerciseFile {
    id: String,
    title: TextField,
    description: TextField,
    /// Le programme de départ. Nommé `code` et non `starter_code` :
    /// c'est un fichier qu'un humain écrit à la main.
    code: String,
    /// Le programme complet, celui qui atteint le but. Facultatif dans
    /// le format — une série de démonstrations n'en a pas —, mais un
    /// exercice livré avec namsdec qui pose un but en a un, et un
    /// contrôle l'exécute.
    #[serde(default)]
    solution: Option<String>,
    /// Le but, en conditions — `["rax == 15"]`. Facultatif : une série
    /// écrite avant que cela existe reste lisible, et un exercice qui
    /// se regarde n'a pas de but à vérifier.
    #[serde(default)]
    goal: Vec<String>,
    /// Le budget d'instructions exécutées. Facultatif.
    #[serde(default)]
    par: Option<u64>,
    /// Le palier : « discovery », « practice », « structures » ou
    /// « mastery ». Facultatif — sans lui, l'exercice est au premier,
    /// ce qui reste vrai d'une série qu'on découvre.
    #[serde(default)]
    level: Option<String>,
    /// Un indice : ce qu'on dit à qui cherche encore. Facultatif —
    /// namsdec en calcule un tout seul quand le trou demande des
    /// instructions que le tampon n'a pas.
    #[serde(default)]
    hint: Option<TextField>,
    /// La théorie : ce qu'il faut avoir compris avant de s'y mettre.
    /// Facultative dans le format, obligatoire dans la série livrée.
    /// Une chaîne fait une page, une liste de chaînes fait des pages
    /// qu'on tourne.
    #[serde(default)]
    theorie: Option<TheorieField>,
    /// La question d'un exercice de lecture. Facultative.
    #[serde(default)]
    question: Option<TextField>,
    /// Sa réponse, en condition — `"rax == 0x20"`. Sans elle, la
    /// question est ignorée : une question sans réponse ne peut rien
    /// trancher, et poser une question à laquelle on ne répondra jamais
    /// est pire que de ne rien demander.
    #[serde(default)]
    answer: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackFile {
    id: String,
    name: String,
    exercises: Vec<ExerciseFile>,
}

/// Un identifiant sert de nom de dossier et d'entrée de menu : on s'en
/// tient à ce qui ne surprend personne.
fn check_id(id: &str) -> Result<(), PackError> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(PackError::BadId(id.to_owned()));
    }
    Ok(())
}

/// Lit une série depuis un fichier, sans l'installer.
///
/// Sert aussi bien au chargement du démarrage qu'à la vérification d'un
/// fichier qu'on s'apprête à installer : rien n'est copié tant que la
/// lecture n'a pas réussi.
pub fn read(path: impl AsRef<Path>) -> Result<Pack, PackError> {
    let text = std::fs::read_to_string(path)?;
    parse(&text)
}

/// Le même travail, à partir du texte du fichier.
pub fn parse(text: &str) -> Result<Pack, PackError> {
    let file: PackFile = serde_json::from_str(text)?;
    check_id(&file.id)?;
    if file.exercises.is_empty() {
        return Err(PackError::Empty);
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut exercises = Vec::with_capacity(file.exercises.len());
    for exercise in file.exercises {
        check_id(&exercise.id)?;
        if exercise.code.trim().is_empty() {
            return Err(PackError::NoCode(exercise.id));
        }
        if !seen.insert(exercise.id.clone()) {
            return Err(PackError::DuplicateId(exercise.id));
        }
        exercises.push(Exercise {
            id: exercise.id,
            title: exercise.title.into(),
            description: exercise.description.into(),
            starter_code: exercise.code,
            solution: exercise
                .solution
                .filter(|programme| !programme.trim().is_empty()),
            goal: exercise.goal,
            hint: exercise.hint.map(Into::into),
            theorie: exercise.theorie.map(Into::into),
            par: exercise.par,
            level: exercise
                .level
                .as_deref()
                .map(Level::by_id)
                .unwrap_or(Level::Discovery),
            // LES DEUX, OU RIEN. Une question sans réponse ne peut rien
            // trancher ; une réponse sans question n'a rien à trancher.
            question: match (exercise.question, exercise.answer) {
                (Some(texte), Some(réponse)) if !réponse.trim().is_empty() => Some(Question {
                    texte: texte.into(),
                    réponse,
                }),
                _ => None,
            },
        });
    }

    Ok(Pack {
        id: file.id,
        name: file.name,
        exercises,
    })
}

#[cfg(test)]
mod goal_tests {
    use super::*;

    /// Le but se lit depuis le fichier, et son absence n'est pas une
    /// erreur : une série écrite avant que cela existe reste lisible.
    #[test]
    fn a_pack_may_or_may_not_carry_goals() {
        let avec = parse(
            r#"{"id":"s","name":"S","exercises":[
                 {"id":"e","title":"T","description":"D","code":"hlt\n",
                  "goal":["rax == 1","rbx == 2"]}]}"#,
        )
        .expect("série lisible");
        assert_eq!(avec.exercises[0].goal, ["rax == 1", "rbx == 2"]);

        let sans = parse(
            r#"{"id":"s","name":"S","exercises":[
                 {"id":"e","title":"T","description":"D","code":"hlt\n"}]}"#,
        )
        .expect("série lisible sans but");
        assert!(sans.exercises[0].goal.is_empty());
    }

    /// Une question et sa réponse se lisent ensemble, ou pas du tout.
    ///
    /// **L'un sans l'autre est ignoré, et c'est voulu** : une question
    /// sans réponse ne peut rien trancher — elle resterait posée pour
    /// toujours —, et une réponse sans question n'a rien à trancher.
    /// Les accepter à moitié donnerait un panneau qui demande quelque
    /// chose et ne répond jamais, ce qui est pire que de ne rien
    /// demander.
    #[test]
    fn une_question_et_sa_réponse_vont_ensemble() {
        let exercice = |champs: &str| -> crate::Exercise {
            let texte = format!(
                r#"{{"id":"s","name":"S","exercises":[
                     {{"id":"e","title":"T","description":"D","code":"hlt\n"{champs}}}]}}"#
            );
            parse(&texte).expect("série lisible").exercises.remove(0)
        };

        let avec = exercice(r#","question":"Que vaut RAX ?","answer":"rax == 0x20""#);
        let question = avec.question.expect("la question est lue");
        assert_eq!(question.texte.get("fr"), "Que vaut RAX ?");
        assert_eq!(question.réponse, "rax == 0x20");
        // Et ce qu'on attend se tire de la condition.
        assert_eq!(crate::reponse::attendue(&question.réponse), "0x20");

        // Les deux moitiés, séparément : ignorées.
        assert!(
            exercice(r#","question":"Que vaut RAX ?""#)
                .question
                .is_none()
        );
        assert!(exercice(r#","answer":"rax == 1""#).question.is_none());
        // Une réponse vide ne vaut pas mieux qu'une réponse absente.
        assert!(
            exercice(r#","question":"Que vaut RAX ?","answer":"  ""#)
                .question
                .is_none()
        );
        // Et rien du tout reste lisible : les cent huit autres
        // exercices n'en portent pas.
        assert!(exercice("").question.is_none());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "id": "mes-exos",
        "name": "Mes exercices",
        "exercises": [
            {
                "id": "echange",
                "title": "Échanger deux registres",
                "description": { "fr": "Sans troisième registre.", "en": "Without a third register." },
                "code": "BITS 64\nsection .text\n    hlt\n"
            }
        ]
    }"#;

    #[test]
    fn a_pack_reads_both_shapes_of_text() {
        let pack = parse(SAMPLE).expect("série valide");
        assert_eq!(pack.id, "mes-exos");
        assert_eq!(pack.name, "Mes exercices");
        assert_eq!(pack.exercises.len(), 1);
        let exercise = &pack.exercises[0];
        // Un titre écrit une seule fois vaut pour les deux langues.
        assert_eq!(exercise.title.get("fr"), "Échanger deux registres");
        assert_eq!(exercise.title.get("en"), "Échanger deux registres");
        // Un énoncé traduit garde ses deux versions.
        assert_eq!(exercise.description.get("en"), "Without a third register.");
        assert!(exercise.starter_code.contains("hlt"));
    }

    #[test]
    fn a_pack_that_would_show_nothing_is_refused() {
        let empty = SAMPLE.replace(r#""exercises": ["#, r#""exercises": [], "ignore": ["#);
        assert!(matches!(parse(&empty), Err(PackError::Format(_))));

        let no_exercise = r#"{"id":"x","name":"X","exercises":[]}"#;
        assert!(matches!(parse(no_exercise), Err(PackError::Empty)));

        let no_code = SAMPLE.replace(r#"BITS 64\nsection .text\n    hlt\n"#, "   ");
        assert!(matches!(parse(&no_code), Err(PackError::NoCode(_))));
    }

    #[test]
    fn identifiers_are_checked_because_they_become_file_names() {
        let bad = SAMPLE.replace("mes-exos", "../ailleurs");
        assert!(matches!(parse(&bad), Err(PackError::BadId(_))));

        let twice = SAMPLE.replace(
            r#""exercises": ["#,
            r#""exercises": [
            {"id":"echange","title":"A","description":"B","code":"BITS 64\nhlt\n"},"#,
        );
        assert!(matches!(parse(&twice), Err(PackError::DuplicateId(_))));
    }
}
