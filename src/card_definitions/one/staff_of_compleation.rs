const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..TAP.cost
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::OwnedByController,
            }),
            program: &[Instruction::DESTROY],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                life: 2,
                ..TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                life: 3,
                ..TAP.cost
            },
            program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                life: 4,
                ..TAP.cost
            },
            program: &[Instruction::draw(1)],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost::mana(generic(5)),
            program: &[Instruction::Untap(Subject::Source)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
