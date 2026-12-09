//! BRO casting restrictions and source-specific exile and free-cast permissions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
use std::num::NonZeroU32;

const WAKE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitNoncreatureCastingThisTurn],
    ),
    ..CardRules::EMPTY
};
const MULTIVERSE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OwnTurnFreeHandOrLibraryTop],
    }],
    ..CardRules::EMPTY
};
const TAX: NonZeroU32 = NonZeroU32::new(2).unwrap();
const PARTITION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::ExileTargetsPlayForOwnersWithOpponentSurcharge(
            TAX,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn noncreature_lock_applies_to_both_players_and_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &WAKE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let effect = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    let own = put(&mut game, p, "Shock", Zone::Hand);
    let theirs = put(&mut game, p.other(), "Shock", Zone::Hand);
    let creature = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, effect, None);
    settle(&mut game);
    assert!(game.observe(p).noncreature_casting_prohibited);
    assert!(game.observe(p.other()).noncreature_casting_prohibited);
    reject(&mut game, Action::AnnounceCast { card: own });
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: theirs });
    settle(&mut game);
    game.finish_cleanup();
    assert!(!game.observe(p).noncreature_casting_prohibited);
    game.state.active = p;
    game.state.priority = p;
    game.state.step = Step::Main1;
    game.state.players[p.index()].mana[3] = 1;
    cast(&mut game, own, Some(Target::Player(p.other())));
}

#[test]
fn hand_or_top_share_a_use_only_at_commit_and_each_provider_is_independent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MULTIVERSE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let hand = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let top = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    game.state.players[p.index()].mana = [0; 6];
    let free = |card, permission| Action::AnnounceFreeFromPermission {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        permission,
    };
    let before = game.snapshot();
    let mut other = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &free(top, first))
        .unwrap();
    act(&mut game, free(top, first));
    other.apply_index(p, other.revision(), index).unwrap();
    assert_eq!(game.snapshot(), other.snapshot());
    pay(&mut game);
    settle(&mut game);
    reject(&mut game, free(hand, first));
    act(&mut game, free(hand, second));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(p).used_free_hand_permissions, [first, second]);
    other.restore(&before).unwrap();
    act(&mut other, free(hand, first));
    pay(&mut other);
    settle(&mut other);
    reject(&mut other, free(top, first));
    other.state.active = p.other();
    other.state.priority = p;
    reject(&mut other, free(top, second));
}

#[test]
fn owner_exile_permission_taxes_opponents_and_remains_independent_of_control() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &PARTITION)]);
    let p = Player::P0;
    for owner in [p, p.other()] {
        let mut game = scenario(p);
        let effect = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
        let target = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
        game.state.objects[target as usize].controller = owner.other();
        cast(&mut game, effect, Some(Target::Card(target)));
        settle(&mut game);
        let object = game.object_ref(target);
        let grant = game
            .state
            .exile_permissions
            .iter()
            .find(|row| row.object == object)
            .unwrap();
        assert_eq!(grant.player, owner);
        assert_eq!(grant.play_surcharge, (owner != p).then_some(TAX));
        game.state.active = owner;
        game.state.priority = owner;
        game.state.players[owner.index()].mana = [0, 0, 0, 0, 1, 1];
        let taxed = Action::AnnounceTaxedExile {
            object,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
            surcharge: TAX,
        };
        if owner == p {
            reject(&mut game, taxed);
            act(&mut game, Action::AnnounceExile { card: target });
        } else {
            reject(&mut game, taxed.clone());
            reject(&mut game, Action::AnnounceExile { card: target });
            game.state.players[owner.index()].mana[5] += 2;
            act(&mut game, taxed);
        }
        pay(&mut game);
        assert_eq!(game.state.players[owner.index()].mana, [0; 6]);
        settle(&mut game);
        assert_eq!(game.object_view(target).controller, owner);
    }
}

const OFF_TURN: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        off_turn_spell_surcharge: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FREE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FreeHandCast],
    }],
    ..CardRules::EMPTY
};
const LEGEND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfSacrificedLegendary { skip: 1 },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 16,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY_PAID: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn an_off_turn_increase_applies_to_normal_and_free_costs_without_changing_mana_value() {
    let _rules =
        fixture_rules::activate(&[(Card::LightningBolt, &OFF_TURN), (Card::HillGiant, &FREE)]);
    let p = Player::P1;
    for free in [false, true] {
        let mut game = scenario(p);
        spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        let spell = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
        let action = if free {
            Action::AnnounceFree {
                card: spell,
                face: CastFace::Normal,
                flash_surcharge: false,
            }
        } else {
            Action::AnnounceCast { card: spell }
        };
        let mut own_turn = game.clone();
        own_turn.state.players[p.index()].mana = [0, 0, 0, u32::from(!free), 0, 0];
        act(&mut own_turn, action.clone());
        pay(&mut own_turn);
        assert_eq!(own_turn.state.players[p.index()].mana, [0; 6]);
        game.state.active = p.other();
        game.state.priority = p;
        game.state.players[p.index()].mana = [0, 0, 0, u32::from(!free), 0, 2];
        reject(&mut game, action.clone());
        game.state.players[p.index()].mana[5] += 1;
        act(&mut game, action);
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(game.state.stack[0].mana_value(), 1);
    }
}

#[test]
fn the_sacrificed_artifacts_legendary_status_is_paid_once_and_copied_with_the_spell() {
    let fork = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &LEGEND), (fork, &COPY_PAID)]);
    let p = Player::P0;
    for (sacrifice, legendary) in [("The Irencrag", true), ("Swiftfoot Boots", false)] {
        let mut game = scenario(p);
        let artifact = put(&mut game, p, sacrifice, Zone::Battlefield);
        let spell = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
        let copier = spawn(&mut game, p, fork, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        let object = game.object_ref(artifact);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert_eq!(
            game.state.stack[0]
                .paid_additional_cost
                .as_ref()
                .unwrap()
                .sacrificed_legendary,
            legendary
        );
        cast(&mut game, copier, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            if legendary { 2 } else { 0 }
        );
    }
}

#[test]
fn unconditional_counter_to_exile_requires_success_and_grants_no_play_permission() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
            &[Instruction::CounterExile],
        ),
        ..CardRules::EMPTY
    };
    let fork = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &COUNTER), (fork, &COPY_PAID)]);
    let p = Player::P0;
    for (name, copied, zone) in [
        ("Grizzly Bears", false, Zone::Exile),
        ("Sphinx of the Final Word", false, Zone::Battlefield),
        ("Grizzly Bears", true, Zone::Battlefield),
    ] {
        let mut g = scenario(p);
        let original = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, original, None);
        let (target, copied_object) = if copied {
            let copier = spawn(&mut g, p, fork, Zone::Hand);
            cast(&mut g, copier, Some(Target::Spell(original)));
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            let spell = g.state.stack.last().unwrap();
            assert!(spell.is_copy);
            (Target::Stack(spell.id), Some(spell.source.unwrap().object))
        } else {
            (Target::Spell(original), None)
        };
        let spell = spawn(&mut g, p, Card::LightningBolt, Zone::Hand);
        cast(&mut g, spell, Some(target));
        settle(&mut g);
        assert_eq!(g.object_view(original).zone, zone);
        if let Some(object) = copied_object {
            assert_eq!(g.object_view(object.card).zone, Zone::Outside);
        }
        assert!(g.state.exile_permissions.is_empty());
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    }
}
