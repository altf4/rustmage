pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING
        .union(Keywords::HASTE)
        .union(Keywords::PROTECTION_WHITE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesMonstrous,
        &[Instruction::DamagePlayers(
            PlayerSet::Opponent,
            AmountValue::Stat(StatValue::OpponentHandSize),
        )],
    )],
    ..CardRules::EMPTY
};
