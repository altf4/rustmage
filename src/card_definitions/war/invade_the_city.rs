pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    INSTANT_OR_SORCERY,
                ))),
                subtype: &["Zombie"],
                remember: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
