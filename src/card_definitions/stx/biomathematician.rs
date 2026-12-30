pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tokens(Card::from_catalogue_id(5347), 1),
        Instruction::put_group_counters(
            BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Fractal")]),
            CounterKind::PlusOne,
            1,
        ),
    ])],
    ..CardRules::EMPTY
};
