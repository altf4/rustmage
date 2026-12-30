pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddCombatRed(
        AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(5)),
        &[Instruction::create_tokens(Card(5272), 1)],
    )],
    ..CardRules::EMPTY
};
