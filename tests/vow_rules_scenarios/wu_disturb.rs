//! CR 702.146. Use real creature, enchantment and Aura characteristics for both
//! kinds of back face before registering any VOW card in the catalogue.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const COST: ManaCost = ManaCost {
    colored: [1, 0, 0, 0, 0, 0],
    generic: 2,
};
const FRONT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(COST),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK_RULE: CardExtras = CardExtras {
    zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
    ..CardExtras::EMPTY
};
const CREATURE_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    extras: &BACK_RULE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
        ],
    }],
    ..CardRules::EMPTY
};
const CURSE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        ..BACK_RULE
    },
    ..CardRules::EMPTY
};

fn announce(game: &Game, card: CardId) -> Action {
    Action::AnnounceDisturb {
        object: game.object_ref(card),
        flash_surcharge: false,
    }
}

fn cast_back(game: &mut Game, card: CardId, target: Target) {
    let action = announce(game, card);
    act(game, action);
    act(game, Action::ChooseTarget { target });
    reject(
        game,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    act(
        game,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 2],
        },
    );
}

#[test]
fn disturb_announces_only_the_graveyard_back_and_preserves_branches_and_attachment() {
    let front = Card::GrizzlyBears;
    let back = Card::from_name("Blanchwood Armor").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (back, &CREATURE_AURA)]);
    rules.pair_faces(front, back);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let id = spawn(&mut g, p, front, Zone::Graveyard);
        let hand = spawn(&mut g, p, front, Zone::Hand);
        let foreign = spawn(&mut g, p.other(), front, Zone::Graveyard);
        let from_grave = announce(&g, id);
        for action in [
            from_grave.clone(),
            announce(&g, hand),
            announce(&g, foreign),
            Action::AnnounceBack { card: hand },
        ] {
            reject(&mut g, action);
        }
        let creature = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
        reject(&mut g, from_grave.clone());
        g.state.players[p.index()].mana[5] = 2;
        g.state.step = Step::Upkeep;
        reject(&mut g, from_grave.clone());
        g.state.step = Step::Main1;

        let snapshot = g.snapshot();
        let index = g
            .legal_actions()
            .iter()
            .position(|a| a == &from_grave)
            .unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut g, from_grave.clone());
        assert_eq!(g.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, from_grave);
        assert_eq!(g.snapshot(), indexed.snapshot());
        for viewer in [p, p.other()] {
            let view = g.observe(viewer).spell_characteristics;
            assert_eq!(
                (
                    view[0].face,
                    view[0].physical_card,
                    view[0].name,
                    view[0].mana_value
                ),
                (CastFace::Back, front, back.name(), 2)
            );
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        let payment = [1, 0, 0, 0, 0, 2];
        act(&mut g, Action::PayCosts { payment });
        let spell = g.state.stack.last().unwrap().clone();
        assert_eq!(
            (
                spell.cast.unwrap().origin,
                spell.cast.unwrap().method,
                spell.mana_value()
            ),
            (Zone::Graveyard, CastMethod::Disturb, 2)
        );
        let mut response = g.clone();
        assert!(response.counter_stack_item(spell.id, false));
        assert_eq!(
            (response.object_view(id).zone, response.object_view(id).card),
            (Zone::Exile, front)
        );
        let mut no_target = g.clone();
        no_target.move_object(creature, Zone::Hand);
        settle(&mut no_target);
        assert_eq!(no_target.object_view(id).zone, Zone::Exile);

        let copy = g.allocate_spell_copy(&spell, p);
        let copy_id = copy.source.unwrap().id;
        g.state.stack.push(copy);
        settle(&mut g);
        for aura in [id, copy_id] {
            let obj = &g.state.objects[aura as usize];
            assert_eq!(
                (obj.card, obj.zone, obj.attached_to),
                (back, Zone::Battlefield, Some(g.object_ref(creature)))
            );
            assert_eq!(g.object_mana_value(aura), 2);
        }
        assert!(g.state.objects[copy_id as usize].is_token());
        g.move_object(creature, Zone::Hand);
        g.state_based_actions();
        assert_eq!(
            (g.object_view(id).zone, g.object_view(id).card),
            (Zone::Exile, front)
        );
    }
}

#[test]
fn disturb_curse_targets_either_player_and_a_bounce_returns_the_physical_front() {
    let front = Card::GrizzlyBears;
    let back = Card::from_name("Grievous Wound").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (back, &CURSE)]);
    rules.pair_faces(front, back);
    for p in [Player::P0, Player::P1] {
        for enchanted in [p, p.other()] {
            let mut g = scenario(p);
            let id = spawn(&mut g, p, front, Zone::Graveyard);
            cast_back(&mut g, id, Target::Player(enchanted));
            settle(&mut g);
            let aura = &g.state.objects[id as usize];
            assert_eq!(
                (aura.card, aura.zone, aura.attached_to_player),
                (back, Zone::Battlefield, Some(enchanted))
            );
            g.move_object(id, Zone::Hand);
            assert_eq!(
                (g.object_view(id).card, g.object_view(id).zone),
                (front, Zone::Hand)
            );
            let action = announce(&g, id);
            reject(&mut g, action);
            g.move_object(id, Zone::Graveyard);
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}
