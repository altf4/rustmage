// Direct typed behavior from complete Oracle and pinned XMage sources.
const OWN: TargetRule = TargetRule::YOUR_CREATURE;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(OWN),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        }),
        kicked_targets: Some(TargetPlan::up_to(usize::MAX, OWN)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
