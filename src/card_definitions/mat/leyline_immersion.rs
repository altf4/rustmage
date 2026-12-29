pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Legendary,
    })),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::Related,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentTrigger(0),
            StaticAbilityFragment::attached_mana(
                CREATURE_KIND,
                ManaProduction::Tagged {
                    production: &ManaProduction::Combination {
                        mask: colors::ALL,
                        amount: 5,
                    },
                    quality: &ManaQuality::restricted(ManaRestriction::SpellManaValueAtLeast(0)),
                },
            ),
        ],
    }],
    extras: &CardExtras {
        enchant_legendary: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
