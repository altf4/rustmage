const CHOOSE_CREATURE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberAnyPermanents,
    players: PlayerSet::Controller,
    filter: SacrificeFilter::CREATURE,
    amount: AmountValue::Fixed(1),
    optional_skip: Some(2),
};
const COUNTERS: Instruction = Instruction::PutRememberedPermanentCounters {
    kind: CounterKind::PlusOne,
    amount: AmountValue::Fixed(2),
};
const LIFELINK: Instruction = Instruction::GrantRememberedCreatures(Keywords::LIFELINK);
const DESTROY: Instruction = Instruction::DestroyCreaturesWithPowerAtMost(2);
const RECOVER: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
        kinds: CREATURE_KIND,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::CREATURE,
    amount: AmountValue::Fixed(2),
    optional_skip: Some(0),
};
const SACRIFICE: Instruction = Instruction::SacrificeGreatestPower(PlayerSet::Opponent);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Counters and lifelink; Destroy small creatures",
            &[CHOOSE_CREATURE, COUNTERS, LIFELINK, DESTROY],
        ),
        SpellMode::untargeted(
            "Counters and lifelink; Recover creatures",
            &[CHOOSE_CREATURE, COUNTERS, LIFELINK, RECOVER],
        ),
        SpellMode::untargeted(
            "Counters and lifelink; Sacrifice greatest power",
            &[CHOOSE_CREATURE, COUNTERS, LIFELINK, SACRIFICE],
        ),
        SpellMode::untargeted(
            "Destroy small creatures; Recover creatures",
            &[DESTROY, RECOVER],
        ),
        SpellMode::untargeted(
            "Destroy small creatures; Sacrifice greatest power",
            &[DESTROY, SACRIFICE],
        ),
        SpellMode::untargeted(
            "Recover creatures; Sacrifice greatest power",
            &[RECOVER, SACRIFICE],
        ),
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
