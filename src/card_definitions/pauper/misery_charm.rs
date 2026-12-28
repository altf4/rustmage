pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Cleric.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Cleric"),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Return target Cleric card from your graveyard to your hand.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Cleric"),
            }),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Target player loses 2 life.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
    ]),
    ..CardRules::EMPTY
};
