// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::ControlledBy {
                players: PlayerSet::Controller,
                kinds: ARTIFACT_KIND,
            },
            predicates: &[TargetPredicate::Subtype("Equipment")],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::Hone,
                amount: AmountValue::Fixed(1),
                remember: false,
            },
        }],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
