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
const COPY: Instruction = Instruction::CopyCapturedSpell {
    count: SpellCopyCount::One,
    retarget: true,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5259),
                amount: 1,
                tapped: false,
            },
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
