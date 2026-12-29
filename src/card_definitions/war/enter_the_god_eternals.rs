pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::DamageRemember {
                amount: AmountValue::Fixed(4),
                record: DamageRecord::Creatures,
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::DamageDealtThisWay),
            Instruction::SelectGroup(1),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4)),
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 4),
        ],
    ),
    ..CardRules::EMPTY
};
