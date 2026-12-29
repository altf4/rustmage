pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::counter_unless_pay(CounterSubject::Targets, 2),
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 2),
        ],
    ),
    ..CardRules::EMPTY
};
