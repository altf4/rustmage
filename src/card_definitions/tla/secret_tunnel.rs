// Direct typed behavior from the pinned Oracle and XMage sources.
const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    keywords: Keywords::CANT_BE_BLOCKED,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..TAP.cost
            },
            targets: TargetPlan::exactly(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::YOUR_CREATURE,
                    constraint: TargetGroupConstraint::SharedCreatureType,
                },
            ),
            program: &[Instruction::cannot_be_blocked(Subject::Targets)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
