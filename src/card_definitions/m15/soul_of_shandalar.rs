const COST: ActivationCost =
    ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2]));
const BURN: ActivatedAbility = ActivatedAbility::battlefield(
    COST,
    TargetPlan::Groups(&[
        TargetSpec::one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        TargetSpec::up_to(
            1,
            TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
            },
        ),
    ]),
    &[Instruction::DamageByGroup { first: 3, other: 3 }],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FIRST_STRIKE,
    activated: &[
        BURN,
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                exile_self: true,
                ..COST
            },
            ..BURN
        },
    ],
    ..CardRules::EMPTY
};
