use super::*;
use rustmage_core::CardName;

pub(super) fn exercise(audit: &mut Audit) {
    {
        const DISPOSSESS: CardRules = CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                    opponent_only: false,
                })),
                &[
                    Instruction::ChooseArtifactCardName,
                    Instruction::ExileAnyNumberTargetNamedCards,
                ],
            ),
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Opt"])
            .other(&["Gingerbrute"])
            .other_top(&["Gingerbrute"])
            .rules("Opt", &DISPOSSESS)
            .start(audit);
        t.cast("Opt", Some(Target::Player(P1)));
        t.pass();
        assert_eq!(t.kind(), K::CardName);
        t.act(Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Gingerbrute").unwrap()),
        });
        assert!(t.game().observe(P1).effect_choice.is_none());
        assert_eq!(t.kind(), K::EffectChoice);
        t.pick(|action| matches!(action, Action::SelectResolutionExile { .. }));
        t.act(Action::FinishSearch);
    }

    {
        const LOOK: CardRules = spell(&[Instruction::SelectTopLandOrCreatureAtMost(
            AmountValue::Fixed(2),
        )]);
        let mut t = Deal::new(&["Opt"])
            .top(&["Hill Giant"])
            .rules("Opt", &LOOK)
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectLibrarySelection);
        let view = t.game().observe(P0).library_selection.unwrap();
        assert_eq!(view.remaining[0].card, named("Hill Giant"));
        assert!(view.candidates.is_empty());
        assert!(t.game().observe(P1).library_selection.is_none());
        t.act(Action::FinishLibrarySelection);
        assert!(t.game().observe(P0).known_library_top[P0.index()].is_some());
    }

    {
        const DISCARD: CardRules = spell(&[Instruction::Discard(PlayerSet::Controller, 1)]);
        const RECOVER: CardRules = spell(&[Instruction::ReturnDiscardedThisTurnToHand]);
        let mut t = Deal::new(&["Opt", "Consider", "Fiery Temper"])
            .rules("Opt", &DISCARD)
            .rules("Consider", &RECOVER)
            .start(audit);
        let madness = t.id("Fiery Temper");
        t.resolve("Opt");
        t.act(Action::Discard { card: madness });
        t.pass();
        assert_eq!(t.kind(), K::ResolutionCasts);
        t.act(Action::FinishResolutionCasts);
        t.resolve("Consider");
        assert_eq!(t.game().object_view(madness).zone, Zone::Hand);
    }
}
