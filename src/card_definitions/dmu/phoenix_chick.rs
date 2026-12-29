pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING
        .union(Keywords::HASTE)
        .union(Keywords::CANT_BLOCK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::attack_with(3, AttackerFilter::Any),
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Red; 2],
                ))],
                1,
            ),
            Instruction::ReturnSourceTappedAttackingWithCounter(CounterKind::PlusOne),
        ],
    )],
    ..CardRules::EMPTY
};
