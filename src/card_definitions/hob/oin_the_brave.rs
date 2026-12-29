// Complete printed obligations from pinned Oracle and XMage sources.
const BONUS: ScalingModifier = ScalingModifier::source(StatValue::HasEnduringStory, 1, 0);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Storied],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HASTE).when(StatValue::HasEnduringStory),
            ),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
