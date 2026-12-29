pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandToTop,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(2),
                optional_skip: None,
            },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Remember,
                },
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::RememberedExileManaValue),
                Instruction::IfRememberedExileCardKind {
                    kinds: INSTANT_OR_SORCERY,
                    skip: 1,
                },
                Instruction::CastRememberedExileFree,
            ],
        },
    ],
    ..CardRules::EMPTY
};
