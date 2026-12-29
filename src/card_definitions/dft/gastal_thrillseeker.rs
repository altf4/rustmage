// Speed starts on entry before the targeted damage trigger; maximum keywords stay live.
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StartYourEngines],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DEATHTOUCH.union(Keywords::HASTE)).when(
                StatValue::AtLeast {
                    value: &StatValue::ControllerSpeed,
                    minimum: 4,
                },
            ),
        )],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage(1), Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
