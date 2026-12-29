const ARTIFACTS: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 16,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const ENCHANTMENTS: CountFilter = CountFilter {
    kind: 32,
    ..ARTIFACTS
};
const COPY: Instruction = Instruction::COPY_SPELL;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::create_tokens(Card::from_catalogue_id(5259), 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SelfCast),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(ARTIFACTS)),
                minimum: 1,
                skip: 1,
            },
            COPY,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(ENCHANTMENTS)),
                minimum: 1,
                skip: 1,
            },
            COPY,
        ],
    }],
    ..CardRules::EMPTY
};
