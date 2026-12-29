// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Villain"),
                ..BattlefieldFilter::YOURS
            }]),
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Grant(Keywords::FLYING),
        }],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 5,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
