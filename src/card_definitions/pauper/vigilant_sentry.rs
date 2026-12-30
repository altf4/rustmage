const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::GRAVEYARD_CARDS,
    minimum: 7,
};
const BONUS: ScalingModifier = ScalingModifier::source(THRESHOLD, 1, 1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUS),
            StaticAbilityFragment::SourceConditionalActivation {
                condition: THRESHOLD,
                ability: 0,
            },
        ],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::grow(Subject::Targets, 3, 3)],
    )],
    ..CardRules::EMPTY
};
