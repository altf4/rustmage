// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::MayTapSourceReflexive { ability: 1 }]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtMost(4),
            }),
            program: &[Instruction::DESTROY],
        },
    ],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Opponent,
                    kinds: 0,
                },
                BattlefieldGroupEffect::RemoveKeywords(
                    Keywords::HEXPROOF_ABILITIES.union(Keywords::INDESTRUCTIBLE),
                ),
            )],
        ),
        ActivatedAbility::crew::<2>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
