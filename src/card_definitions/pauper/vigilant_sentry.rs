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
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        program: &[Instruction::grow(Subject::Targets, 3, 3)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
