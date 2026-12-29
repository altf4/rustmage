// Direct Oracle and official release-note behavior; the pinned XMage card class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::HandMiracle {
            filter: CastFilter::InstantSorcery,
            ability: 1,
        }],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OPPONENT_UPKEEP,
            &Instruction::may_discard_to_draw(1, 1),
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Reflexive),
            &[Instruction::OfferMiracleCast(generic(2))],
        ),
    ],
    ..CardRules::EMPTY
};
