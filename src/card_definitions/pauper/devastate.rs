pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::DESTROY,
            Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Each),
                    target_amount: 0,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
