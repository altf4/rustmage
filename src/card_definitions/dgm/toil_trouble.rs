pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::SelectGroup(1),
            Instruction::damage_amount(AmountValue::TargetPlayerHandSize),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(20067),
            Card::from_catalogue_id(20068),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
