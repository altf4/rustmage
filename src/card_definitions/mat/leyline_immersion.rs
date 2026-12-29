pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Legendary,
    })),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentTrigger(0),
            StaticAbilityFragment::AttachmentMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: 31,
                    amount: 5,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellManaValueAtLeast(0),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            }),
        ],
    }],
    extras: &CardExtras {
        enchant_legendary: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
