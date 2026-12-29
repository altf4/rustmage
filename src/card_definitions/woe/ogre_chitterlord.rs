// Direct typed behavior from the paired Oracle and pinned XMage sources.
// A kindred Rat can receive the power modifier before it becomes a creature.
const RATS: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Rat"),
    basic: false,
    other: false,
    cards_only: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(5323), 2),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(RATS),
                    minimum: Some(5),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Rat")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
