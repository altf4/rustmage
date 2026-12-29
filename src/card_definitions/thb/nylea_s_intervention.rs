pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Search your library for up to X land cards",
            &[Instruction::SearchScaled {
                spec: SearchSpec::reveal_to_hand(SearchFilter::Land, 0),
                maximum: AmountValue::ChosenX,
            }],
        ),
        SpellMode::untargeted(
            "Deal twice X damage to each creature with flying",
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Multiple {
                        value: &AmountValue::ChosenX,
                        factor: 2,
                    },
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: None,
                },
            }],
        ),
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
