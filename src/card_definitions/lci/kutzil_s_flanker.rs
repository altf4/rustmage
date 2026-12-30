pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Put a +1/+1 counter on this creature for each creature that left the battlefield under your control this turn.",
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::ControlledCreatureDeparturesThisTurn),
            }],
        ),
        SpellMode::untargeted(
            "You gain 2 life and scry 2.",
            &[Instruction::gain_life(2), Instruction::scry(2)],
        ),
        SpellMode {
            text: "Exile target player's graveyard.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ])])],
    ..CardRules::EMPTY
};
