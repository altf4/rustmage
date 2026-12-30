pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::lose_and_gain_life(2), Instruction::draw(1)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
