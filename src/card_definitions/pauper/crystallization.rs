pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureTargeted { spells_only: false },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEventPermanent],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 0,
            colored: [1, 1, 0, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
