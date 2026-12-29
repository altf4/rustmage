// The back face of The Legend of Roku.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddCombatRed(
        AmountValue::Fixed(4),
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::create_tokens(Card(5707), 1)],
    )],
    ..CardRules::EMPTY
};
