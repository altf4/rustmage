pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: CREATURE_KIND,
        }),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            costs: &[ResolutionCost::generic(AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::PartySize),
            ]))],
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
