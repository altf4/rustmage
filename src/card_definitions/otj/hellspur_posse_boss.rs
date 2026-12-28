const MERCENARY: Card = Card::from_catalogue_id(5612);

const fn outlaw_haste(subtype: &'static str) -> KeywordGrant {
    KeywordGrant {
        condition: None,
        requires_life_gain: false,
        filter: CreatureFilter {
            subtype: Some(subtype),
            ..CreatureFilter::OTHER_YOURS
        },
        source_only: false,
        own_turn: false,
        keywords: Keywords::HASTE,
    }
}

const ASSASSINS: KeywordGrant = outlaw_haste("Assassin");
const MERCENARIES: KeywordGrant = outlaw_haste("Mercenary");
const PIRATES: KeywordGrant = outlaw_haste("Pirate");
const ROGUES: KeywordGrant = outlaw_haste("Rogue");
const WARLOCKS: KeywordGrant = outlaw_haste("Warlock");

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(MERCENARY, 2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(ASSASSINS),
            StaticAbilityFragment::KeywordGrant(MERCENARIES),
            StaticAbilityFragment::KeywordGrant(PIRATES),
            StaticAbilityFragment::KeywordGrant(ROGUES),
            StaticAbilityFragment::KeywordGrant(WARLOCKS),
        ],
    }],
    ..CardRules::EMPTY
};
