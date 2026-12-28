// Pinned Oracle and XMage: sacrifice kicker changes the single target's reduction.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -6,
                toughness: -6,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -2,
                toughness: -2,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
