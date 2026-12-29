const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;
const CONTROLLED_ARTIFACT: TargetRule = TargetRule::your_permanent(ARTIFACT_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                ..TAP.cost
            },
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::Filtered {
                    base: &CONTROLLED_ARTIFACT,
                    predicate: &TargetPredicate::Nontoken,
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::ActivationX,
                Instruction::CopyTargetForSourceIncarnation,
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
