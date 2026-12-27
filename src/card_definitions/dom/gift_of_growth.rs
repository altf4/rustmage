pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::Untap,
            Instruction::IfKicked { skip: 2 },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 4,
                toughness: 4,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            ..ManaCost::ZERO
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
