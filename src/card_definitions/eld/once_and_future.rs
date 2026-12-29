const OWN_CARD: TargetRule = TargetRule::in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(OWN_CARD),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &OWN_CARD,
                    constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                },
            ),
        ]),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Green),
                minimum: 3,
                skip: 2,
            },
            Instruction::all_targets(TargetMove::Hand),
            Instruction::Skip(4),
            // The unmodified spell keeps the two roles separate even if a target left.
            Instruction::SelectGroup(0),
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
