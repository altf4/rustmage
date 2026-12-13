//! Discard triggers bind a whole batch, and private card choice precedes reflexive targeting.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ANY: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    nonland: false,
    other: false,
    source_only: false,
    tokens: None,
    subtype: None,
    keywords: Keywords::NONE,
    artifact_enchantment_or_token: false,
};

const BOTTOM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                    kinds: 12,
                    to_bottom: true,
                },
                players: PlayerSet::Controller,
                filter: ANY,
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                    kinds: 12,
                    to_bottom: false,
                },
                players: PlayerSet::Controller,
                filter: ANY,
                amount: 1,
                optional_skip: None,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::RememberedExileManaValue),
        ],
    ),
    ..CardRules::EMPTY
};
const WITNESS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DiscardedOneOrMoreExcludingKinds {
            relation: CastRelation::You,
            excluded: 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileDiscardBatchForCast,
            players: PlayerSet::Controller,
            filter: ANY,
            amount: 1,
            optional_skip: Some(0),
        }],
    }],
    ..CardRules::EMPTY
};
const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};
const DISCARD_DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardOneReflexiveManaValueMatching {
                kinds: 12,
                ability: 0,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::DamageScaled(
            AmountValue::DiscardedCardManaValue,
        )],
    }],
    ..CardRules::EMPTY
};
fn resolve(g: &mut Game, id: CardId) {
    cast(g, id, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn pick(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}

#[test]
fn graveyard_exile_and_optional_bottom_use_owned_kinds_and_only_completed_moves() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &BOTTOM), (Card::Divination, &EXILE)]);
    let p = Player::P0;
    for exile in [false, true] {
        let mut g = scenario(p);
        let a = put(&mut g, p, "Shock", Zone::Graveyard);
        let b = put(&mut g, p, "Big Score", Zone::Graveyard);
        let wrong = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        let foreign = put(&mut g, p.other(), "Shock", Zone::Graveyard);
        let spell = spawn(
            &mut g,
            p,
            if exile { Card::Divination } else { opt },
            Zone::Hand,
        );
        resolve(&mut g, spell);
        assert_eq!(g.state.pending, Pending::EffectChoice { player: p });
        for invalid in [wrong, foreign] {
            let bad = pick(&g, invalid);
            reject(&mut g, bad);
        }
        assert!(g.legal_actions().contains(&pick(&g, a)));
        if exile {
            reject(&mut g, Action::ChooseOptional { accept: false });
        } else {
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            settle(&mut decline);
            assert_eq!(decline.state.players[p.index()].cards_drawn_this_turn, 0);
        }
        let action = pick(&g, b);
        act(&mut g, action);
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if exile { 4 } else { 1 }
        );
        if exile {
            assert_eq!(g.object_view(b).zone, Zone::Exile);
        } else {
            assert_eq!(g.state.players[p.index()].library[0], b);
        }
        assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    }
}

#[test]
fn a_nonland_discard_batch_offers_one_exact_arrival_and_only_the_chosen_spell() {
    let opt = Card::from_name("Opt").unwrap();
    let bow = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &DISCARD), (bow, &WITNESS)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let witness = spawn(&mut g, p, bow, Zone::Battlefield);
    let land = put(&mut g, p, "Treasure Vault", Zone::Hand);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    let bears = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let old = put(&mut g, p, "Shock", Zone::Graveyard);
    let spell = spawn(&mut g, p, opt, Zone::Hand);
    resolve(&mut g, spell);
    for id in [land, shock, bears] {
        act(&mut g, Action::Discard { card: id });
    }
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().id, witness);
    assert_eq!(trigger.discard_event.unwrap().amount, 2);
    assert_eq!(g.state.stack.len(), 1);
    // A newly arrived copy of the old card cannot stand in for its former incarnation.
    g.move_object(bears, Zone::Hand);
    g.move_object(bears, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for id in [old, bears, land] {
        let bad = pick(&g, id);
        reject(&mut g, bad);
    }
    let save = g.snapshot();
    let mut indexed = g.clone();
    let action = pick(&g, shock);
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
    settle(&mut g);
    let grant = g
        .observe(p.other())
        .exile_permissions
        .into_iter()
        .find(|perm| perm.object.card == shock)
        .unwrap();
    assert!(grant.cast_only);
    assert_eq!(grant.player, p);
    assert!(
        g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::AnnounceExile{card} if *card==shock))
    );
    indexed.restore(&save).unwrap();
    act(&mut indexed, Action::ChooseOptional { accept: false });
    settle(&mut indexed);
    assert_eq!(indexed.object_view(shock).zone, Zone::Graveyard);
}

#[test]
fn discard_draw_finishes_before_any_qualified_reflexive_target_and_never_targets_for_a_land() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &DISCARD_DRAW)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let hit = put(&mut g, p, "Divination", Zone::Hand);
    let land = put(&mut g, p, "Forest", Zone::Hand);
    let spell = spawn(&mut g, p, opt, Zone::Hand);
    resolve(&mut g, spell);
    let mut no_trigger = g.clone();
    act(&mut no_trigger, Action::Discard { card: land });
    settle(&mut no_trigger);
    assert_eq!(no_trigger.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(no_trigger.object_view(creature).damage, 0);
    act(&mut g, Action::Discard { card: hit });
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert!(matches!(g.state.pending, Pending::Targets { .. }));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}
