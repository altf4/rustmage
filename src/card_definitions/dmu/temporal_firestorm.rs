pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PhaseOutChosenControlled {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                maximum: AmountValue::KickerCount,
            },
            Instruction::damage_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(5),
            ),
        ],
    ),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost::with_symbols(1, &[ChoiceColor::White]),
            ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
