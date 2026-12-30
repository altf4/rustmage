// Pinned XMage HiveMindCoprocessor: each controlled artifact creature acquires its own trigger.
const COMBAT_PLAYER: TriggerCondition = TriggerCondition::COMBAT_DAMAGE_TO_PLAYER;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledArtifactCreatureTrigger { ability: 0 }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&COMBAT_PLAYER),
        &[Instruction::may_pay_life(1, 1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
