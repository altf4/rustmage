// Back-face milling precedes an optional, non-targeted exact Elf-card exile cost.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::DEATHTOUCH,
    deck_limit: None,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTransforms,
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileGraveyard,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        subtype: Some("Elf"),
                        ..SacrificeFilter::ANY
                    },
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Green],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
