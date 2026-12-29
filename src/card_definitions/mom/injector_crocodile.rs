const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(3),
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Hand,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::dies(&[INCUBATE])],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            discard: true,
            ..ActivationCost::mana(generic(2))
        },
        cycling: true,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        ))],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
