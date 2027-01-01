use super::*;

#[path = "../m15_support/predicaments.rs"]
mod guesses;

pub(super) fn exercise(audit: &mut Audit) {
    // The same answer can authorize a cast, require a private finish, or
    // leave the controller with a legal cast they decline to make.
    let mut first_question = None;
    let mut no_cast = None;
    for (name, greater, castable, cast) in [
        ("Serra Angel", true, false, false),
        ("Grizzly Bears", true, true, false),
        ("Forest", true, false, false),
        ("Serra Angel", false, true, true),
    ] {
        let mut t = Deal::new(&["Hill Giant", "Serra Angel", "Grizzly Bears"])
            .rules("Hill Giant", &guesses::WATCH)
            .start(audit);
        t.until(K::Attackers);
        t.act(Action::Attack {
            card: t.id("Hill Giant"),
        });
        t.act(Action::FinishAttackers);
        t.until(K::HandCardChoice);
        let chosen = t.game().object_ref(t.id(name));
        t.reject(Action::ChooseHandCard { object: None });
        t.act(Action::ChooseHandCard {
            object: Some(chosen),
        });
        assert_eq!(t.kind(), K::GuessManaValue);
        assert_eq!(t.game().actor(), Some(P1));
        // Compare all history, including the viewer's serialized legal domains.
        let position = t.position();
        assert!(
            *first_question.get_or_insert_with(|| position.clone()) == position,
            "the guessing player's evidence leaked the hidden choice"
        );
        let question = t.game().observe(P1).mana_value_guess.unwrap();
        assert_eq!((question.greater_than, question.chosen), (4, None));
        t.act(Action::ChooseOptional { accept: greater });
        assert_eq!(t.kind(), K::ResolutionCasts);
        assert_eq!(t.game().actor(), Some(P0));
        let answer = t.game().observe(P0).mana_value_guess.unwrap();
        assert_eq!(answer.chosen, Some(chosen));
        assert_eq!(answer.guessed_greater, Some(greater));
        let offer = Action::CastFreeDuringResolution {
            object: chosen,
            face: CastFace::Normal,
        };
        if cast {
            t.act(offer);
            t.finish_payment();
            assert_eq!(
                t.game().state.stack.last().unwrap().cast.unwrap().payment,
                [0; 6]
            );
        } else if castable {
            assert!(t.game().legal_actions().contains(&offer));
        } else {
            t.reject(offer);
        }
        t.act(Action::FinishResolutionCasts);
        assert!(t.game().observe(P0).mana_value_guess.is_none());
        assert_eq!(t.kind(), K::Priority);
        t.act(Action::Pass);
        if !cast {
            assert_eq!(t.game().actor(), Some(P1));
            let position = t.position();
            assert!(
                *no_cast.get_or_insert_with(|| position.clone()) == position,
                "the guessing player's history revealed the reason no spell was cast"
            );
        }
        t.act(Action::Pass);
        assert_eq!(t.game().on_battlefield(chosen.card), cast);
    }
}
