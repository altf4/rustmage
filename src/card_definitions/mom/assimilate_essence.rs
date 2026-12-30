pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | BATTLE_KIND)),
        &[
            Instruction::CounterUnlessPay {
                subject: CounterSubject::Targets,
                costs: &[ResolutionCost::generic(AmountValue::Fixed(4))],
                exile: false,
                unpaid_skip: 1,
            },
            Instruction::CreateTokensEnteringWithCounters {
                token: Card::from_catalogue_id(6068),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};
