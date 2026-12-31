use super::*;

const MANA_VALUE: StatExpr = StatExpr {
    value: StatValue::LinkedExileManaValue,
    multiplier: 1,
    offset: 0,
};

const LORE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        entry_link_graveyard_exile: Some(SearchFilter::Kinds(INSTANT_KIND | SORCERY_KIND)),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(MANA_VALUE),
            toughness: Some(MANA_VALUE),
        })],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtCombatDamage,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::CastOneLinkedDuringResolution,
        ],
    }],
    ..CardRules::EMPTY
};

const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::mill(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&["Opt", "Hill Giant"])
        .top(&["Divination"])
        .rules("Opt", &MILL)
        .rules("Hill Giant", &LORE)
        .start(audit);
    t.resolve("Opt");
    t.cast("Hill Giant", None);
    t.pass();
    assert_eq!(t.kind(), K::EntryExile);
    let public = t.game().observe(P1).entry_exile.unwrap();
    let linked = t.game().object_ref(t.id("Divination"));
    let setup = t.game().object_ref(t.id("Opt"));
    assert_eq!(public.candidates.len(), 2);
    assert!(public.candidates.contains(&linked));
    assert!(public.candidates.contains(&setup));
    t.reject(Action::FinishEntryExile);
    t.act(Action::ChooseEntryExile { object: linked });
    let source = t.game().object_ref(t.id("Hill Giant"));
    let exiled = t.game().object_ref(linked.card);
    let links = t.game().observe(P1).linked_exile;
    assert_eq!(links.len(), 1);
    assert_eq!((links[0].source, links[0].exiled), (source, exiled));
    assert_eq!(t.game().object_view(source.card).power, 3);

    t.until(K::Attackers);
    t.act(Action::Attack { card: source.card });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    t.act(Action::FinishBlockers);
    t.until(K::EffectChoice);
    t.act(Action::Sacrifice { object: source });
    assert_eq!(t.kind(), K::ResolutionCasts);
    t.act(Action::CastExiledDuringResolution {
        object: exiled,
        face: CastFace::Normal,
    });
    t.finish_payment();
    if t.kind() == K::ResolutionCasts {
        t.act(Action::FinishResolutionCasts);
    }
    assert_eq!(t.game().object_view(source.card).zone, Zone::Graveyard);
    t.pass();
    assert_eq!(t.game().object_view(linked.card).zone, Zone::Graveyard);
}
