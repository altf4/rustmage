// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
    }],
    extras: &CardExtras {
        adventure_spell: Some(Card(5566)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
