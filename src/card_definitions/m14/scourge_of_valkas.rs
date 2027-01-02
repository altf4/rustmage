pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Dragon"]),
        )),
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Dragon"),
                ..CountFilter::controlled(0)
            }))),
            players: None,
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};
