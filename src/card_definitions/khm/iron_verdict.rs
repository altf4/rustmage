pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::damage(5)],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
