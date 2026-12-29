const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            guard: ActivationGuard::at_least(StatValue::HasCitysBlessing, 1),
            program: &[Instruction::gain_life(3), Instruction::draw(1)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
