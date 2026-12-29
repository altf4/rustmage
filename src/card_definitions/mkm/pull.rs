const CREATURE_CARD: TargetRule = TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::Grouped {
                base: &CREATURE_CARD,
                constraint: TargetGroupConstraint::SameGraveyard,
            },
        ),
        &[
            Instruction::ReturnGraveyardTargetsWithHasteAndDelayedSacrifice {
                permanent_haste: false,
            },
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(3287)),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 1, 0, 0],
                generic: 4,
            },
            ManaCost {
                colored: [0, 0, 0, 2, 0, 0],
                generic: 4,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
