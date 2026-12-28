use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const DISCARD: CardRules = spell(&[Instruction::Discard(PlayerSet::Controller, 2)]);
    const MAKE: CardRules = spell(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGraveyardCreatureForZombieCopy,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: Some(1),
        },
        Instruction::CreateRememberedCopiesWithKeywords(Keywords::HASTE),
    ]);
    let mut t = Deal::new(&["Opt", "Shock", "Grizzly Bears", "Savannah Lions"])
        .rules("Shock", &DISCARD)
        .rules("Opt", &MAKE)
        .start(audit);
    t.resolve("Shock");
    let bear = t.id("Grizzly Bears");
    let lion = t.id("Savannah Lions");
    for card in [bear, lion] {
        t.act(Action::Discard { card });
    }
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    let object = t.game().object_ref(bear);
    let stale = ObjectRef {
        generation: object.generation - 1,
        ..object
    };
    t.reject(Action::SelectResolutionExile { object: stale });
    t.act(Action::SelectResolutionExile { object });
    assert_eq!(t.game().object_view(bear).zone, Zone::Exile);
    assert_eq!(t.game().object_view(lion).zone, Zone::Graveyard);
    let token = t.game().controlled_token_ids(P0).next().unwrap();
    let view = t.game().object_view(token);
    assert_eq!(view.card, named("Grizzly Bears"));
    assert!(view.has_subtype("Zombie") && view.keywords.contains(Keywords::HASTE));
}
