const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::mana(generic(2)),
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(6))
            },
            targets: one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
            program: &[Instruction::DESTROY],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
