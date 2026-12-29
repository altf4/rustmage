// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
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
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
