// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        program: &[Instruction::DESTROY],
    }],

    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Behold,
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Goblin"),
                ..SacrificeFilter::ANY
            },
        }),
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
