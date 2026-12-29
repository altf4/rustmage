pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(3287)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
