const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::to_battlefield(SearchFilter::Land, 1, true)),
    ])],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(2, &ChoiceColor::ALL)),
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(3),
            },
            Instruction::GrantExiledResultFreePlayThisTurn,
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
