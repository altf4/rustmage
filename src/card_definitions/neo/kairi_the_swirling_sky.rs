pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::ward::<3>(),
        TriggeredAbility::dies(&[Instruction::modal(&[
            SpellMode {
                text: "Return nonland permanents with total mana value 6 or less",
                targets: TargetPlan::up_to(
                    usize::MAX,
                    TargetRule::Grouped {
                        base: &TargetRule::NONLAND_PERMANENT,
                        constraint: TargetGroupConstraint::TotalManaValueAtMost(6),
                    },
                ),
                program: &[Instruction::RETURN_TO_HAND],
            },
            SpellMode::untargeted(
                "Mill six and return up to two instants or sorceries",
                &[
                    Instruction::mill(PlayerSet::Controller, 6),
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                            kinds: INSTANT_OR_SORCERY,
                        },
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter {
                            kinds: INSTANT_OR_SORCERY,
                            ..SacrificeFilter::ANY
                        },
                        amount: AmountValue::Fixed(2),
                        optional_skip: Some(0),
                    },
                ],
            ),
        ])]),
    ],
    ..CardRules::EMPTY
};
