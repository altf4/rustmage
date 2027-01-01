use super::*;

#[test]
fn private_manifest_reconstructs_both_the_look_and_remainder_after_a_fresh_public_slot() {
    const PICK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::OptionalBottom,
                },
                look: LibraryLook::Fixed(2),
                destination: LibraryPickDestination::Manifest,
                public: false,
                maximum_mana_value: None,
            })],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    for bottom in [false, true] {
        let mut trial = Deal::new(&["Opt"])
            .rules("Opt", &PICK)
            .top(&["Grizzly Bears", "Shock", "Island"])
            .start(&mut audit);
        trial.resolve("Opt");
        assert_eq!(trial.kind(), K::EffectLibrarySelection);
        let cards = trial
            .game()
            .observe(P0)
            .library_selection
            .unwrap()
            .remaining;
        assert_eq!(cards.len(), 2);
        assert!(trial.game().observe(P1).library_selection.is_none());
        let chosen = cards[usize::from(bottom)].id;
        let other = cards[usize::from(!bottom)].id;
        trial.act(Action::SelectLibrary { card: chosen });
        trial.act(Action::FinishLibrarySelection);
        let public = trial.game().observe(P1);
        assert!(public.library_selection.is_none());
        assert_eq!(public.face_down_permanents[0].underlying, None);
        assert_ne!(public.face_down_permanents[0].object.card, chosen);
        assert_eq!(trial.kind(), K::EffectLibrarySelection);
        assert_eq!(
            trial
                .game()
                .observe(P0)
                .library_selection
                .unwrap()
                .remaining[0]
                .id,
            other
        );
        trial.act(if bottom {
            Action::OrderLibraryBottom { card: other }
        } else {
            Action::FinishLibrarySelection
        });
        let library = &trial.game().state.players[P0.index()].library;
        assert_eq!(
            if bottom {
                library.first()
            } else {
                library.last()
            },
            Some(&other)
        );
    }
    audit.check(&[K::EffectLibrarySelection]);
}
