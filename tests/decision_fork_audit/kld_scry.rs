//! Both seats reconstruct their part of a simultaneous private scry.
use super::*;

#[test]
fn kld_optional_simultaneous_scries_reconstruct_both_private_looks() {
    const SCRY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::enters(&[Instruction::MayScryOneEach])],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Grizzly Bears"])
            .rules("Grizzly Bears", &SCRY)
            .top(&["Opt"])
            .other_top(&["Shock"])
            .start(&mut audit);
        trial.resolve("Grizzly Bears");
        trial.pass();
        assert_eq!(trial.kind(), K::EffectOptional);
        trial.act(Action::ChooseOptional { accept: true });
        assert_eq!(trial.kind(), K::EffectOptional);
        assert_eq!(trial.game().actor(), Some(P1));
        trial.act(Action::ChooseOptional { accept: true });
        assert_eq!(trial.kind(), K::EffectLibrary);
        assert_eq!(trial.game().actor(), Some(P0));
        let own = trial.game().observe(P0).known_library_top;
        let other = trial.game().observe(P1).known_library_top;
        let first = own[P0.index()].unwrap();
        let second = other[P1.index()].unwrap();
        assert_eq!(first.card, named("Opt"));
        assert_eq!(second.card, named("Shock"));
        assert!(own[P1.index()].is_none() && other[P0.index()].is_none());
        trial.act(Action::ArrangeLibrary {
            card: first.object.card,
            destination: LibraryDestination::Bottom,
        });
        assert_eq!(trial.kind(), K::EffectLibrary);
        assert_eq!(trial.game().actor(), Some(P1));
        assert_eq!(trial.game().top_library_card(P0), Some(first.object.card));
        let choices = trial.game().observe(P1).simultaneous_scry.unwrap();
        assert_eq!(
            choices.destinations,
            [Some(LibraryDestination::Bottom), None]
        );
        trial.act(Action::ArrangeLibrary {
            card: second.object.card,
            destination: LibraryDestination::Top,
        });
        assert_ne!(trial.game().top_library_card(P0), Some(first.object.card));
        assert_eq!(trial.game().top_library_card(P1), Some(second.object.card));
    }
    audit.check(&[K::EffectOptional, K::EffectLibrary]);
}
