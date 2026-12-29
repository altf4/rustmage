const GRAVE_CARD: TargetRule = TargetRule::graveyard(0, TargetRelation::Any);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(
                2,
                TargetRule::Grouped {
                    base: &GRAVE_CARD,
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::Exile,
            Instruction::SelectGroup(1),
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(692)),
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 1,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
