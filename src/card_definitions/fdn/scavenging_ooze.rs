// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(2),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
