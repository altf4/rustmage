pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLASH,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 1, 1, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnUnblockedAttacker,
                filter: SacrificeFilter {
                    subtype: Some("Rogue"),
                    ..SacrificeFilter::CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandSourceAttackingChosenDefender],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::DamagedPlayerObject {
                zone: TargetZone::Graveyard,
                kinds: 0,
            },
            predicate: &TargetPredicate::Permanent,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL),
        ],
    }],
    ..CardRules::EMPTY
};
