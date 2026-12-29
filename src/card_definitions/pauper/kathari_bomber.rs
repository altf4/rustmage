pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::create_tokens(Card(5324), 2),
            Instruction::SacrificeSource,
        ],
    )],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black, ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
