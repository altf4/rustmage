// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        other: true,
                        ..SacrificeFilter::ANY
                    },
                    2,
                ),
                Instruction::gain_life(1),
                Instruction::draw(1),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::Object(ObjectTarget {
                nonland: true,
                max_mana: 3,
                ..ObjectTarget::ANY
            })),
            &[Instruction::DESTROY],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(11682))],
        ),
    ],
    ..CardRules::EMPTY
};
