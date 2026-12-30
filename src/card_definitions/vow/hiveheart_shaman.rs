pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLandWithoutControlledLandType,
            1,
            false,
        )),
    ])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green])),
            &[Instruction::CreateTokensThenCounters {
                token: Card::from_catalogue_id(5249),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Stat(StatValue::ControllerDomain),
            }],
        )
    }],
    ..CardRules::EMPTY
};
