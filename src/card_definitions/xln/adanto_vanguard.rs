const ATTACK_BONUS: ScalingModifier = ScalingModifier::source(StatValue::SourceAttacking, 2, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ATTACK_BONUS)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 4,
            ..ActivationCost::ZERO
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    ..CardRules::EMPTY
};
