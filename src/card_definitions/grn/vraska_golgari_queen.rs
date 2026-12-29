// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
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
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::Object(ObjectTarget {
                    nonland: true,
                    max_mana: 3,
                    ..ObjectTarget::ANY
                })),
                &[Instruction::DESTROY],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-9),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(11682))],
            )
        },
    ],
    ..CardRules::EMPTY
};
