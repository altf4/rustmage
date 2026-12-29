const RETURN: Instruction = Instruction::ChooseGraveyardPermanentReturnAtMost {
    kinds: 1 | 64,
    amount: AmountValue::SnowManaSpent,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Destroy,
                ),
                RETURN,
            ],
        },
        SpellMode {
            text: "Planeswalkers",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter {
                        kinds: 64,
                        ..BattlefieldFilter::ANY
                    }]),
                    BattlefieldGroupEffect::Destroy,
                ),
                RETURN,
            ],
        },
    ]),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
