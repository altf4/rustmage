// Complete Oracle/XMage: live other-Goblin haste, exact this-combat token requirement, gated mana.
const HASTE: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::OTHER_YOURS.with_subtype("Goblin"),
    Keywords::HASTE,
);
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StartYourEngines],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(HASTE)],
    },
    StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceMaxSpeedActivation(0)],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::CreateTokensAttackThisCombat {
            token: Card(5324),
            amount: 1,
        }],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::CountSubtype {
            color: 3,
            subtype: "Goblin",
        },
    )])],
    ..CardRules::EMPTY
};
