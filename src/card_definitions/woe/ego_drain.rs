// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealHandDiscard { excluded_kinds: 2 },
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Faerie"),
                        ..CountFilter::controlled(0)
                    }),
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 1,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHand,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
