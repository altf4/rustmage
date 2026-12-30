pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5271),
            amount: AmountValue::Stat(StatValue::ControllerDomain),
            tapped: false,
        }],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[
                Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1)),
                Instruction::gain_life(3),
            ],
        )
    }],
    ..CardRules::EMPTY
};
