//! Exact named-search choices continue with the same visibility after a fork.
use super::*;
use rustmage_core::CardName;

pub(super) fn exercise(audit: &mut Audit) {
    const SEARCH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[
                Instruction::ChooseNonartifactNonlandCardName,
                Instruction::ExileAnyNumberTargetNamedCardsAndReplaceHand,
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&["Opt"])
        .other(&["Bear Cub", "Gingerbrute"])
        .other_top(&["Bear Cub"])
        .rules("Opt", &SEARCH)
        .start(audit);
    trial.cast("Opt", Some(Target::Player(P1)));
    trial.pass();
    assert_eq!(trial.kind(), K::CardName);
    trial.act(Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name("Bear Cub").unwrap()),
    });
    assert_eq!(trial.kind(), K::EffectChoice);
    assert!(trial.game().observe(P1).effect_choice.is_none());
    trial.pick(|action| matches!(action, Action::SelectResolutionExile { .. }));
    trial.act(Action::FinishSearch);
}
