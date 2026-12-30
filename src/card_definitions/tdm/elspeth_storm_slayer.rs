// Complete Oracle and pinned XMage implementation.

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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5318), 1)],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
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
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                min_mana: 3,
                ..ObjectTarget::OPPONENTS
            })),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
