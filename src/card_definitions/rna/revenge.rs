pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::DoubleControllerLifeTotal,
            Instruction::LoseHalfLifeRoundedUp(PlayerSet::Targeted),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11376)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
