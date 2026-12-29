pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
        &[Instruction::CreateHastyCopiesWithDelayedSacrifice(
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
