// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Investigate {
                players: PlayerSet::MostCreatures,
                clue: Card::from_catalogue_id(5296),
                amount: AmountValue::Fixed(1),
            },
            Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Destroy),
        ],
    ),
    ..CardRules::EMPTY
};
