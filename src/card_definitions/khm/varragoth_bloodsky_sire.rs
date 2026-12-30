pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            one(TargetRule::PLAYER),
            &[Instruction::SearchFor {
                player: PlayerSet::Targeted,
                required: true,
                spec: SearchSpec {
                    filter: SearchFilter::Any,
                    maximum: 1,
                    destination: SearchDestination::Top,
                    tapped: false,
                    reveal: false,
                },
            }],
        )
    }],
    ..CardRules::EMPTY
};
