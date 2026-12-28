pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(4)),
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5346),
                amount: AmountValue::ExcessDamage,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
