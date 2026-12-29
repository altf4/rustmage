pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledSubtype("Frog"),
            ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: colors::BLUE | colors::GREEN,
                    amount: 1,
                },
                quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
            },
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SELF_OR_YOUR_CREATURE_ENTERS,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
            },
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
