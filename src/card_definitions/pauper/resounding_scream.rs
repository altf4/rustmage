pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::DiscardRandom(PlayerSet::Targeted, 1)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::DiscardRandom(PlayerSet::Targeted, 2)],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        5,
        &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
