pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::RememberCount(AmountValue::Stat(StatValue::ControllerHandSize)),
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::RememberedCount,
                subtype: &["Zombie"],
                remember: false,
            },
        ],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
