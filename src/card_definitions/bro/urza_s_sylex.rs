pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White; 2]))
            },
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Each,
                    filter: SacrificeFilter::LAND,
                    amount: AmountValue::Fixed(6),
                    optional_skip: None,
                },
                Instruction::DestroyPermanentsExceptRemembered,
            ],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            destinations: &[crate::engine::Zone::Exile],
            ..DepartureRule::ANY
        }),
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Kinds(PLANESWALKER_KIND),
                1,
            )),
        ],
    )],
    ..CardRules::EMPTY
};
