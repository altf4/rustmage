pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::OwnedByController,
            }),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 2,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 3,
                ..ActivationCost::TAP
            },
            &[Instruction::Proliferate(AmountValue::Fixed(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 4,
                ..ActivationCost::TAP
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(5)),
            &[Instruction::Untap(Subject::Source)],
        ),
    ],
    ..CardRules::EMPTY
};
