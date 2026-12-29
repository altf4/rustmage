const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        targets: TargetPlan::exactly(2, TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[Instruction::EXILE, Instruction::Explore(Subject::Source)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
