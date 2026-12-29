// Complete Oracle and pinned XMage implementation.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
const TOKEN_DOUBLING: ReplacementSpec = ReplacementSpec::DoubleTokens {
    effects_only: false,
};
const STATIC: StaticAbilityGroup = StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(0, TOKEN_DOUBLING)],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[STATIC],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(1), &[Instruction::create_tokens(Card(5318), 1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(0),
                &[
                    Instruction::affect_group(
                        BattlefieldGroup::YOUR_CREATURES,
                        BattlefieldGroupEffect::AddCounters {
                            kind: CounterKind::PlusOne,
                            amount: AmountValue::Fixed(1),
                            remember: true,
                        },
                    ),
                    Instruction::GrantRememberedCreaturesUntilNextTurn(Keywords::FLYING),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-3),
                one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    min_mana: 3,
                    ..ObjectTarget::OPPONENTS
                })),
                &[Instruction::DESTROY],
            )
        },
    ],
    ..CardRules::EMPTY
};
