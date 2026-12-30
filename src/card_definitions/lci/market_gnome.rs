// Direct typed behavior from the paired Oracle and XMage sources.
const PAYOFF: &[Instruction] = &[Instruction::gain_life(1), Instruction::draw(1)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[
        TriggeredAbility::dies(PAYOFF),
        TriggeredAbility::untargeted(TriggerCondition::SelfExiledWhileCrafting, PAYOFF),
    ],
    ..CardRules::EMPTY
};
