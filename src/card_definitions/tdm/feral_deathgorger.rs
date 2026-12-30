pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Grouped {
                base: &TargetRule::graveyard(0, TargetRelation::Any),
                constraint: TargetGroupConstraint::SameGraveyard,
            },
        ),
        program: &[Instruction::EXILE],
    }],
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    extras: &CardExtras {
        adventure_identity: Some("Feral Deathgorger // Dusk Sight"),
        omen_spell: Some(Card(5224)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
