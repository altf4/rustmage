// Direct typed rules from the pinned Oracle and XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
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
            guard: ActivationGuard::at_least(StatValue::HasCitysBlessing, 1),
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            program: &[Instruction::draw(1)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
