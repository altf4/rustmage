const OWN_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(OWN_CARD),
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &OWN_CARD,
                    constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                },
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Green),
                minimum: 3,
                skip: 2,
            },
            Instruction::ReturnAllTargetsToHand,
            Instruction::Skip(4),
            // The unmodified spell keeps the two roles separate even if a target left.
            Instruction::SelectGroup(0),
            Instruction::ReturnToHand,
            Instruction::SelectGroup(1),
            Instruction::TopLibrary,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
