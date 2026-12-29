// Complete direct typed behavior from full pinned Oracle and XMage sources.
const MAX_SPEED: StatValue = StatValue::AtLeast {
    value: &StatValue::ControllerSpeed,
    minimum: 4,
};
const BOOST: ScalingModifier = ScalingModifier::source(MAX_SPEED, 1, 1);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StartYourEngines],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::MENACE).when(MAX_SPEED),
            ),
            StaticAbilityFragment::ScalingModifier(BOOST),
        ],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::NONE,
    static_groups: GROUPS,
    activated: &[],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealTargetHandChoose {
            kinds: INSTANT_OR_SORCERY,
            exile: false,
        }],
    }],
    ..CardRules::EMPTY
};
