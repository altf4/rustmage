const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(1)),
        program: &[Instruction::AddMana(ManaProduction::any_color(1))],
        once_per_turn: true,
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
